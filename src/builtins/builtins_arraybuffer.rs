// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-arraybuffer.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::array::array_1;
use crate::lib::atomic::MEMORY_ORDER_SEQ_CST;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::NULLOPT_STATIC;
use crate::lib::utility::PairBackingStore;
use crate::src::base::atomicops::relaxed_memcpy;
use crate::src::base::logging::{check, check_eq_2, cmp_eq_impl_6, v8_fatal};
use crate::src::base::strong_alias::{HasGuardRegions, InitializedFlag, ResizableFlag, SharedFlag};
use crate::src::base::vector::vector_of_object;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_failure_on_exception_5, throw_new_error_return_failure,
};
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::numbers::conversions::try_number_to_size;
use crate::src::objects::backing_store::{BackingStore, GrowMode, ResizeOrGrowResult, WasmMemoryFlag};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_js_array_buffer, is_js_array_buffer_heap_object, is_wasm_memory_object,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::copy_bytes;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_objects::WasmMemoryObject;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

macro_rules! check_shared {
    ($expected:expr, $name:expr, $method:expr, $isolate:expr) => {
        if *Ptr::to(&mut $name.is_shared()).value_move() != $expected {
            return $isolate.throw(
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    $isolate
                        .factory()
                        .new_type_error_with_2_args_js_array_buffer_handle(
                            crate::src::common::message_template::MessageTemplate::IncompatibleMethodReceiver,
                            $isolate.factory().new_string_from_ascii_checked(
                                $method,
                                crate::src::common::globals::AllocationType::Young,
                            ),
                            $name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
    };
}
pub(crate) use check_shared;

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-arraybuffer-objects

#[cfg(not(feature = "libv8.so"))]
/// Tries to allocate a BackingStore given the input configuration. Either
/// returns the BackingStore or a message template that should be thrown as
/// range_error.
pub unsafe fn try_allocate_backing_store(
    isolate: Ptr<Isolate>,
    shared: SharedFlag,
    resizable: ResizableFlag,
    length: DirectHandle<Object, Handle<Object>>,
    max_length: DirectHandle<Object, Handle<Object>>,
    initialized: InitializedFlag,
) -> PairBackingStore {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    let mut byte_length: usize = 0;
    let mut max_byte_length: usize = 0;
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new());
    let max_allocatable = isolate.array_buffer_allocator().dyn_max_allocation_size();
    rt::dcheck!(max_allocatable <= JSArrayBuffer::MAX_BYTE_LENGTH);
    const { assert!(JSArrayBuffer::MAX_BYTE_LENGTH == JSTypedArray::MAX_BYTE_LENGTH) };
    if !try_number_to_size(length.deref_object(), byte_length.p()) || byte_length > max_allocatable {
        return PairBackingStore::with_u1_backing_store_move(
            Ptr::to(&mut Ptr::null()),
            MessageTemplate::InvalidArrayBufferLength,
        );
    }
    if !*resizable.to_ref() {
        backing_store.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(BackingStore::allocate(isolate, byte_length, shared, initialized)).0,
        ));
    } else {
        if !try_number_to_size(max_length.deref_object(), max_byte_length.p()) || max_byte_length > max_allocatable {
            return PairBackingStore::with_u1_backing_store_move(
                Ptr::to(&mut Ptr::null()),
                MessageTemplate::InvalidArrayBufferMaxLength,
            );
        }
        if byte_length > max_byte_length {
            return PairBackingStore::with_u1_backing_store_move(
                Ptr::to(&mut Ptr::null()),
                MessageTemplate::InvalidArrayBufferMaxLength,
            );
        }
        let mut page_size: usize = 0;
        let mut initial_pages: usize = 0;
        let mut max_pages: usize = 0;
        let maybe_range_error = JSArrayBuffer::get_resizable_backing_store_page_configuration_impl(
            isolate,
            byte_length,
            max_byte_length,
            page_size.p(),
            initial_pages.p(),
            max_pages.p(),
        );
        if maybe_range_error.has_value() {
            return PairBackingStore::with_u1_backing_store(Ptr::to(&mut Ptr::null()), *maybe_range_error.value());
        }
        backing_store.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                isolate,
                byte_length,
                max_byte_length,
                page_size,
                initial_pages,
                max_pages,
                WasmMemoryFlag::NotWasm,
                shared,
                HasGuardRegions::new(false),
            ))
            .0,
        ));
    }
    // Range errors bailed out earlier; only the failing allocation needs to be
    // caught here.
    if !backing_store.to_bool() {
        return PairBackingStore::with_u1_backing_store_move(
            Ptr::to(&mut Ptr::null()),
            MessageTemplate::ArrayBufferAllocationFailed,
        );
    }
    PairBackingStore::with_u1_nullopt_t(backing_store.p(), NULLOPT_STATIC.p())
}

pub unsafe fn construct_buffer(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<JSReceiver>,
    length: DirectHandle<Object, Handle<Object>>,
    max_length: DirectHandle<Object, Handle<Object>>,
    initialized: InitializedFlag,
) -> TaggedObject {
    // We first try to convert the sizes and collect any possible range errors. If
    // no errors are observable we create the BackingStore before the
    // JSArrayBuffer to avoid a complex dance during setup. We then always create
    // the AB before throwing a possible error as the creation is observable.
    let shared = SharedFlag::new(target.deref().base.base.ne(target.native_context().array_buffer_fun().base.base));
    let resizable: ResizableFlag =
        if max_length.is_null() { ResizableFlag::new(false) } else { ResizableFlag::new(true) };
    // BackingStore allocation may GC which is not observable itself.
    rt::scoped!(
        PairBackingStore,
        parts = try_allocate_backing_store(isolate, shared, resizable, length, max_length, initialized)
    );
    let backing_store = parts.first.p();
    let range_error = parts.second.p();
    let mut result = <DirectHandle<JSObject>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        result.p(),
        JSObject::make(target, new_target, DirectHandle::new(), NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper)
    );
    let array_buffer = cast::<JSArrayBuffer, JSObject, _, DirectHandle<JSArrayBuffer>>(result);
    let backing_store_creation_failed = !backing_store.to_bool();
    array_buffer.setup(
        shared,
        if backing_store_creation_failed { ResizableFlag::new(false) } else { resizable },
        shared_ptr::from_unique_ptr(backing_store),
        isolate,
        TaggedUnion::from_tagged_smi(JSArrayBuffer::NO_VIEW),
    );
    if backing_store_creation_failed {
        check!(range_error.has_value(), c"range_error.has_value()");
        throw_new_error_return_failure!(isolate, new_range_error(*range_error.value_mut()));
    }
    TaggedObject::from_tagged_impl(array_buffer.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer-constructor
    pub unsafe fn ArrayBufferConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer-constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    // DCHECK(*target == target->native_context()->array_buffer_fun() || *target ==
    //     target->native_context()->shared_array_buffer_fun());
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_direct_handle(
                MessageTemplate::ConstructorNotFunction,
                direct_handle_tagged::<String, _, Handle_2<String>>(target.shared().name(), isolate)
            )
        );
    }
    // [[Construct]]
    let new_target = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
        args.new_target(),
    ));
    let length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let mut number_length = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        number_length.p(),
        Object::to_integer_direct_handle(isolate, length)
    );
    if Object::number_value_object(number_length.deref_object()) < 0.0 {
        throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
    }
    let mut number_max_length = DirectHandle::<Object, Handle<Object>>::new();
    let mut max_length = DirectHandle::<Object, Handle<Object>>::new();
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    assign_return_failure_on_exception_5!(
        isolate,
        max_length.p(),
        JSObject::read_from_options_bag(
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().max_byte_length_string()),
            isolate
        )
    );
    if !is_undefined_object(max_length.deref_object()) {
        if target.deref().base.base.eq(target.native_context().array_buffer_fun().base.base) {
            isolate.count_usage(UseCounterFeature::ResizableArrayBuffer);
        } else {
            isolate.count_usage(UseCounterFeature::GrowableSharedArrayBuffer);
        }
        assign_return_failure_on_exception_3!(
            isolate,
            number_max_length.p(),
            Object::to_integer_direct_handle(isolate, max_length)
        );
        if Object::number_value_object(number_length.deref_object())
            > Object::number_value_object(number_max_length.deref_object())
        {
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferMaxLength));
        }
    }
    construct_buffer(isolate, target, new_target, number_length, number_max_length, InitializedFlag::new(true))
}

impl CppBuiltin {
    /// This is a helper to construct an ArrayBuffer with uinitialized memory.
    /// This means the caller must ensure the buffer is totally initialized in
    /// all cases, or we will expose uinitialized memory to user code.
    pub unsafe fn ArrayBufferConstructor_DoNotInitialize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // This is a helper to construct an ArrayBuffer with uinitialized memory.
        // This means the caller must ensure the buffer is totally initialized in
        // all cases, or we will expose uinitialized memory to user code.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_constructor_do_not_initialize(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_constructor_do_not_initialize(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = <DirectHandle<JSFunction>>::with_object(isolate.native_context().array_buffer_fun(), isolate);
    let length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    construct_buffer(
        isolate,
        target,
        DirectHandle::from_direct_handle_js_function(target),
        length,
        DirectHandle::new(),
        InitializedFlag::new(false),
    )
}

pub unsafe fn slice_helper(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
    is_shared: bool,
    to_immutable: bool,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let start = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let end = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    // * If Type(O) is not Object, throw a type_error exception.
    // * If O does not have an [[ArrayBufferData]] internal slot, throw a
    //   type_error exception.
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    // * [AB] If IsSharedArrayBuffer(O) is true, throw a type_error exception.
    // * [SAB] If IsSharedArrayBuffer(O) is false, throw a type_error exception.
    check_shared!(is_shared, array_buffer, method_name, isolate);
    // * [AB] If IsDetachedBuffer(buffer) is true, throw a type_error exception.
    if !is_shared && array_buffer.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayDetachedErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // * [AB] Let len be O.[[ArrayBufferByteLength]].
    // * [SAB] Let len be O.[[ArrayBufferByteLength]].
    let len = array_buffer.get_byte_length() as f64;
    // * Let relativeStart be ? ToInteger(start).
    let mut relative_start = 0.0f64;
    assign_return_failure_on_exception!(
        isolate,
        relative_start.p(),
        Object::integer_value_direct_handle(isolate, start)
    );
    // * If relativeStart < 0, let first be max((len + relativeStart), 0); else
    //   let first be min(relativeStart, len).
    let first: f64 =
        if relative_start < 0.0 { rt::max(len + relative_start, 0.0f64) } else { rt::min(relative_start, len) };
    // * If end is undefined, let relativeEnd be len; else let relativeEnd be ?
    //   to_integer(end).
    let mut relative_end = 0.0f64;
    if is_undefined_object(end.deref_object()) {
        relative_end = len;
    } else if !Object::integer_value_direct_handle(isolate, end).to(relative_end.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // * If relativeEnd < 0, let final be max((len + relativeEnd), 0); else let
    //   final be min(relativeEnd, len).
    let final_: f64 = if relative_end < 0.0 { rt::max(len + relative_end, 0.0f64) } else { rt::min(relative_end, len) };
    // * Let newLen be max(final-first, 0).
    let new_len: f64 = rt::max(final_ - first, 0.0f64);
    let new_len_obj =
        DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(new_len));
    // * [AB] Let ctor be ? SpeciesConstructor(O, %ArrayBuffer%).
    // * [SAB] Let ctor be ? SpeciesConstructor(O, %SharedArrayBuffer%).
    let constructor_fun = <DirectHandle<JSFunction>>::from_handle(if is_shared {
        isolate.shared_array_buffer_fun()
    } else {
        isolate.array_buffer_fun()
    });
    let mut ctor = DirectHandle::<Object, Handle<Object>>::new();
    if to_immutable {
        // In the sliceToImmutable case we unconditionally create an immutable
        // buffer with the default ctr.
        // * Let newBuffer be ? AllocateImmutableArrayBuffer(%ArrayBuffer%, newLen,
        // fromBuf, first, newLen).
        ctor = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(constructor_fun);
    } else if !Object::species_constructor(
        isolate,
        DirectHandle::from_handle(cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver())),
        constructor_fun,
    )
    .to_direct_handle_ptr(ctor.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // * Let new be ? Construct(ctor, newLen).
    let mut ctor_args = array_1 { __elems: [new_len_obj] };
    let mut new_obj = DirectHandle::<Object, Handle<Object>>::new();
    if !Execution::make(isolate, ctor, vector_of_object(ctor_args.p()).to_vector()).to_js_receiver_object(new_obj.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let new_ = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(new_obj);
    // * NOTE: Side-effects of the above steps may have detached or resized O.

    // * If new does not have an [[ArrayBufferData]] internal slot, throw a
    //   type_error exception.
    // DCHECK(is_js_array_buffer(*new));
    if !to_immutable {
        if !is_js_array_buffer_heap_object(new_.deref().base) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_2_args_js_receiver_direct_handle(
                    MessageTemplate::IncompatibleMethodReceiver,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                    new_
                )
            );
        }
    }
    // * [AB] If IsSharedArrayBuffer(new) is true, throw a type_error exception.
    // * [SAB] If IsSharedArrayBuffer(new) is false, throw a type_error exception.
    let new_array_buffer = cast::<JSArrayBuffer, JSReceiver, _, DirectHandle<JSArrayBuffer>>(new_);
    if *Ptr::to(&mut new_array_buffer.is_shared()).value_move() != is_shared {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_array_buffer_direct_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        new_array_buffer,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    if to_immutable {
        new_array_buffer.make_immutable(isolate);
        // * If IsDetachedBuffer(O) is true, throw a type_error exception.
        // * Let fromBuf be O.[[ArrayBufferData]].
        // * Let currentLen be O.[[ArrayBufferByteLength]].
        // * If currentLen < final, throw a range_error exception.
        rt::dcheck!(!is_shared);
        if array_buffer.was_detached() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayDetachedErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        let current_len = array_buffer.get_byte_length();
        if (current_len as f64) < final_ {
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
        }
    } else {
        // The created ArrayBuffer might or might not be resizable, since the
        // species constructor might return a non-resizable or a resizable buffer.

        // * [AB] If IsDetachedBuffer(new) is true, throw a type_error exception.
        if !is_shared && new_array_buffer.was_detached() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayDetachedErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        if !is_shared && new_array_buffer.is_immutable() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        // * [AB] If SameValue(new, O) is true, throw a type_error exception.
        if !is_shared
            && Object::same_value(TaggedObject::from_tagged_impl(new_.deref().base.base), args.receiver().deref().base)
        {
            throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::ArrayBufferSpeciesThis));
        }
        // * [SAB] If new.[[ArrayBufferData]] and O.[[ArrayBufferData]] are the same
        //         Shared Data Block values, throw a type_error exception.
        if is_shared && new_array_buffer.backing_store() == array_buffer.backing_store() {
            throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::SharedArrayBufferSpeciesThis));
        }
        // * If new.[[ArrayBufferByteLength]] < newLen, throw a type_error exception.
        let new_array_buffer_byte_length = new_array_buffer.get_byte_length();
        if (new_array_buffer_byte_length as f64) < new_len {
            throw_new_error_return_failure!(
                isolate,
                new_type_error(
                    (if is_shared {
                        MessageTemplate::SharedArrayBufferTooShort
                    } else {
                        MessageTemplate::ArrayBufferTooShort
                    })
                )
            );
        }
        // * [AB] NOTE: Side-effects of the above steps may have detached O.
        // * [AB] If IsDetachedBuffer(O) is true, throw a type_error exception.
        if !is_shared && array_buffer.was_detached() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayDetachedErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
    }
    // * Let fromBuf be O.[[ArrayBufferData]].
    // * Let toBuf be new.[[ArrayBufferData]].
    // * Perform CopyDataBlockBytes(toBuf, 0, fromBuf, first, newLen).
    let first_size: usize = rt::f64_to_usize(first);
    let mut new_len_size: usize = rt::f64_to_usize(new_len);
    // DCHECK_GE(new_array_buffer->get_byte_length(), new_len_size);
    if new_len_size != 0 {
        let from_byte_length = array_buffer.get_byte_length();
        rt::dcheck!(!to_immutable || new_len_size <= from_byte_length.wrapping_sub(first_size));
        if !to_immutable && !is_shared && *array_buffer.is_resizable_by_js().to_ref() {
            // The above steps might have resized the underlying buffer. In that case,
            // only copy the still-accessible portion of the underlying data.
            if first_size > from_byte_length {
                // Nothing to copy.
                return TaggedObject::from_tagged_impl(new_.deref().base.base);
            }
            if new_len_size > from_byte_length.wrapping_sub(first_size) {
                new_len_size = from_byte_length.wrapping_sub(first_size);
            }
        }
        rt::dcheck!(first_size <= from_byte_length);
        rt::dcheck!(from_byte_length.wrapping_sub(first_size) >= new_len_size);
        let from_data = array_buffer.backing_store().cast::<u8>().add(first_size);
        let to_data = new_array_buffer.backing_store().cast::<u8>();
        if is_shared {
            relaxed_memcpy(to_data.cast(), from_data.cast(), new_len_size);
        } else {
            copy_bytes(to_data, from_data, new_len_size);
        }
    }
    TaggedObject::from_tagged_impl(new_.deref().base.base)
}

/// https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.slice
pub unsafe fn builtin_impl_shared_array_buffer_prototype_slice(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"SharedArrayBuffer.prototype.slice".p();
    slice_helper(args, isolate, method_name, true, false)
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeSlice(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.slice
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shared_array_buffer_prototype_slice(args, isolate).ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.slice
    /// ArrayBuffer.prototype.slice ( start, end )
    pub unsafe fn ArrayBufferPrototypeSlice(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.slice
        // ArrayBuffer.prototype.slice ( start, end )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_slice(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_slice(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let method_name = c"ArrayBuffer.prototype.slice".p();
    slice_helper(args, isolate, method_name, false, false)
}

pub unsafe fn resize_helper(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
    is_shared: bool,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1 Let O be the this value.
    // 2. Perform ? RequireInternalSlot(O, [[ArrayBufferMaxByteLength]]).
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    if *Ptr::to(&mut array_buffer.is_resizable_by_js()).value_move() != true {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_array_buffer_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        array_buffer,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    // [RAB] 3. If IsSharedArrayBuffer(O) is true, throw a *type_error* exception
    // [GSAB] 3. If IsSharedArrayBuffer(O) is false, throw a *type_error* exception
    check_shared!(is_shared, array_buffer, method_name, isolate);
    // Let newByteLength to ? ToIntegerOrInfinity(newLength).
    let new_length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let mut number_new_byte_length = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        number_new_byte_length.p(),
        Object::to_integer_direct_handle(isolate, new_length)
    );
    // [RAB] If IsDetachedBuffer(O) is true, throw a type_error exception.
    if !is_shared {
        if array_buffer.was_detached() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayDetachedErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        if array_buffer.is_immutable() {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
    }
    // [RAB] If newByteLength < 0 or newByteLength >
    // O.[[ArrayBufferMaxByteLength]], throw a range_error exception.

    // [GSAB] If newByteLength < currentByteLength or newByteLength >
    // O.[[ArrayBufferMaxByteLength]], throw a range_error exception.
    let mut new_byte_length: usize = 0;
    if !try_number_to_size(number_new_byte_length.deref_object(), new_byte_length.p()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::InvalidArrayBufferResizeLength,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    let extension = array_buffer.extension();
    // Only resizable ArrayBuffer should get here.
    rt::check!(*extension.is_resizable_by_js().to_ref(), v8_fatal, c"extension->is_resizable_by_js()");
    let _cmp = cmp_eq_impl_6(extension.is_shared(), SharedFlag::from_copy(is_shared));
    rt::check!(_cmp, v8_fatal, c"extension->is_shared() == SharedFlag(is_shared)");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = extension.backing_store());
    if is_shared && new_byte_length < backing_store.byte_length(MEMORY_ORDER_SEQ_CST) {
        // `backing_store->byte_length(std::memory_order_seq_cst)` above is
        // equivalent to the GSAB path of JSArrayBuffer::get_byte_length.

        // GrowableSharedArrayBuffer is only allowed to grow.
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::InvalidArrayBufferResizeLength,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    if new_byte_length > array_buffer.max_byte_length() {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::InvalidArrayBufferResizeLength,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // [RAB] Let hostHandled be ? HostResizeArrayBuffer(O, newByteLength).
    // [GSAB] Let hostHandled be ? HostGrowArrayBuffer(O, newByteLength).
    // If hostHandled is handled, return undefined.

    if backing_store.is_wasm_memory() {
        // WebAssembly memories cannot shrink, and must be a multiple of the page
        // size.
        if new_byte_length % WASM_PAGE_SIZE != 0 {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidArrayBufferResizeLength,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        let memory = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_handle_js_array_buffer(array_buffer),
                DirectHandle::from_handle_symbol(isolate.factory().array_buffer_wasm_memory_symbol()),
            )
            .to_handle_checked_2(),
        );
        check!(is_wasm_memory_object(memory.deref_object()), c"IsWasmMemoryObject(*memory)");
        // WasmMemoryObject::Grow handles updating byte_length, as it's used by both
        // ArrayBuffer.prototype.resize and WebAssembly.Memory.prototype.grow.
        let new_pages = (new_byte_length / WASM_PAGE_SIZE) as u32;
        let old_pages = WasmMemoryObject::grow(
            isolate,
            cast::<WasmMemoryObject, Object, _, _>(memory),
            new_pages,
            GrowMode::GrowTo,
        );
        if old_pages == -1 {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::OutOfMemory,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        if old_pages as u32 > new_pages {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidArrayBufferResizeLength,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if !is_shared {
        // [RAB] Let oldBlock be O.[[ArrayBufferData]].
        // [RAB] Let newBlock be ? CreateByteDataBlock(newByteLength).
        // [RAB] Let copyLength be min(newByteLength, O.[[ArrayBufferByteLength]]).
        // [RAB] Perform CopyDataBlockBytes(newBlock, 0, oldBlock, 0, copyLength).
        // [RAB] NOTE: Neither creation of the new Data Block nor copying from the
        // old Data Block are observable. Implementations reserve the right to
        // implement this method as in-place growth or shrinkage.
        if !matches!(backing_store.resize_in_place(isolate, new_byte_length), ResizeOrGrowResult::Success) {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::OutOfMemory,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        // TypedsArrays in optimized code may go out of bounds. Trigger deopts
        // through the ArrayBufferDetaching protector.
        if new_byte_length < array_buffer.byte_length() {
            // TODO(olivf, 467645277): Try to resize only the view and avoid firing
            // the protector.
            if Protectors::is_array_buffer_detaching_intact(isolate) {
                Protectors::invalidate_array_buffer_detaching(isolate);
            }
        }
        isolate.heap_mut().resize_array_buffer_extension(
            extension,
            new_byte_length.wrapping_sub(array_buffer.byte_length()) as isize,
        );
        // [RAB] Set O.[[ArrayBufferByteLength]] to newLength.
        array_buffer.set_byte_length(new_byte_length);
    } else {
        // [GSAB] (Detailed description of the algorithm omitted.)
        let result = backing_store.grow_in_place(isolate, new_byte_length);
        if matches!(result, ResizeOrGrowResult::Failure) {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::OutOfMemory,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        if matches!(result, ResizeOrGrowResult::Race) {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidArrayBufferResizeLength,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        // Invariant: byte_length for a GSAB is 0 (it needs to be read from the
        // BackingStore). Don't use the byte_length getter, which DCHECKs that it's
        // not used on growable SharedArrayBuffers
        check_eq_2!(0, array_buffer.byte_length_unchecked(), c"0 == array_buffer->byte_length_unchecked()");
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// https://tc39.es/ecma262/#sec-get-sharedarraybuffer.prototype.bytelength
/// get SharedArrayBuffer.prototype.byteLength
pub unsafe fn builtin_impl_shared_array_buffer_prototype_get_byte_length(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get SharedArrayBuffer.prototype.byteLength".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    // 2. Perform ? RequireInternalSlot(O, [[ArrayBufferData]]).
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    // 3. If IsSharedArrayBuffer(O) is false, throw a TypeError exception.
    check_shared!(true, array_buffer, method_name, isolate);
    // DCHECK_IMPLIES(!array_buffer->get_backing_store()->is_wasm_memory(), array_buffer->max_byte_length() ==
    //     array_buffer->get_backing_store()->max_byte_length());
    // 4. Let length be ArrayBufferByteLength(O, SeqCst).
    let byte_length = array_buffer.get_byte_length();
    // 5. Return F(length).
    isolate.factory().new_number_from_size(byte_length).deref().base
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGetByteLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-get-sharedarraybuffer.prototype.bytelength
        // get SharedArrayBuffer.prototype.byteLength
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shared_array_buffer_prototype_get_byte_length(args, isolate).ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.resize
    /// ArrayBuffer.prototype.resize(new_size)
    pub unsafe fn ArrayBufferPrototypeResize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.resize
        // ArrayBuffer.prototype.resize(new_size)
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_resize(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_resize(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"ArrayBuffer.prototype.resize".p();
    let is_shared = false;
    resize_helper(args, isolate, method_name, is_shared)
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreserveResizability {
    ToFixedLength,
    PreserveResizability,
    ToImmutable,
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn array_buffer_transfer(
    isolate: Ptr<Isolate>,
    array_buffer: DirectHandle<JSArrayBuffer>,
    new_length: DirectHandle<Object, Handle<Object>>,
    preserve_resizability: PreserveResizability,
    method_name: Ptr<i8>,
) -> TaggedObject {
    let max_allocatable = isolate.array_buffer_allocator().dyn_max_allocation_size();
    rt::dcheck!(max_allocatable <= JSArrayBuffer::MAX_BYTE_LENGTH);
    // 2. If IsSharedArrayBuffer(arrayBuffer) is true, throw a TypeError
    // exception.
    if *Ptr::to(&mut array_buffer.is_shared()).value_move() != false {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_array_buffer_direct_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        array_buffer,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut new_byte_length: usize = 0;
    if is_undefined_object(new_length.deref_object()) {
        // 3. If newLength is undefined, then
        //   a. Let newByteLength be arrayBuffer.[[ArrayBufferByteLength]].
        new_byte_length = array_buffer.get_byte_length();
    } else {
        // 4. Else,
        //   a. Let newByteLength be ? ToIndex(newLength).
        let mut number_new_byte_length = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_3!(
            isolate,
            number_new_byte_length.p(),
            Object::to_integer_direct_handle(isolate, new_length)
        );
        if Object::number_value_object(number_new_byte_length.deref_object()) < 0.0 {
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
        }
        if !try_number_to_size(number_new_byte_length.deref_object(), new_byte_length.p())
            || new_byte_length > max_allocatable
        {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidArrayBufferResizeLength,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
    }
    // 5. If IsDetachedBuffer(arrayBuffer) is true, throw a TypeError exception.
    if array_buffer.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayDetachedErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    if array_buffer.is_immutable() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    let resizable: ResizableFlag;
    let new_max_byte_length: usize;
    if matches!(preserve_resizability, PreserveResizability::PreserveResizability)
        && *array_buffer.is_resizable_by_js().to_ref()
    {
        // 6. If preserveResizability is preserve-resizability and
        //    IsResizableArrayBuffer(arrayBuffer) is true, then
        //   a. Let newMaxByteLength be arrayBuffer.[[ArrayBufferMaxByteLength]].
        new_max_byte_length = array_buffer.max_byte_length();
        resizable = ResizableFlag::new(true);
    } else {
        // 7. Else,
        //   a. Let newMaxByteLength be empty.
        new_max_byte_length = new_byte_length;
        resizable = ResizableFlag::new(false);
    }
    // 8. If arrayBuffer.[[ArrayBufferDetachKey]] is not undefined, throw a
    //     type_error exception.
    if !is_undefined_object(array_buffer.detach_key_with_isolate(isolate)) || !array_buffer.is_detachable() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error(MessageTemplate::DataCloneErrorNonDetachableArrayBuffer)
        );
    }
    // After this point the steps are not observable and are performed out of
    // spec order.

    // Case 1: We don't need a BackingStore.
    let result_buffer: DirectHandle<JSArrayBuffer> = if new_byte_length == 0 && !*resizable.to_ref() {
        // 15. Perform ! DetachArrayBuffer(arrayBuffer).
        JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
        // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
        //    newMaxByteLength).
        //
        // Nothing to do for steps 10-14.
        <DirectHandle<JSArrayBuffer>>::from_handle(
            isolate
                .factory()
                .new_js_array_buffer_and_backing_store_usize(
                    0,
                    new_max_byte_length,
                    InitializedFlag::new(false),
                    resizable,
                    AllocationType::Young,
                )
                .to_handle_checked(),
        )
    } else {
        // Case 2: We can reuse the same BackingStore.
        rt::scoped!(shared_ptr<BackingStore>, from_backing_store = array_buffer.get_backing_store());
        if from_backing_store.to_bool()
            && !*from_backing_store.is_resizable_by_js().to_ref()
            && !*resizable.to_ref()
            && new_byte_length == array_buffer.get_byte_length()
        {
            // TODO(syg): Consider realloc when the default ArrayBuffer allocator's
            // Reallocate does better than copy.
            //
            // See https://crbug.com/330575496#comment27

            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            <DirectHandle<JSArrayBuffer>>::from_handle(
                isolate
                    .factory()
                    .new_js_array_buffer(shared_ptr::new_move(from_backing_store.p()), AllocationType::Young),
            )
        } else {
            // Case 3: We can't reuse the same BackingStore. Copy the buffer.

            if new_byte_length > new_max_byte_length {
                throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
            }
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            let mut new_buffer = <DirectHandle<JSArrayBuffer>>::new();
            let result =
                MaybeDirectHandle::from_maybe_handle(isolate.factory().new_js_array_buffer_and_backing_store_usize(
                    new_byte_length,
                    new_max_byte_length,
                    InitializedFlag::new(false),
                    resizable,
                    AllocationType::Young,
                ));
            if !result.to_handle(new_buffer.p()) {
                throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::ArrayBufferAllocationFailed));
            }
            // 10. Let copyLength be min(newByteLength,
            //    arrayBuffer.[[ArrayBufferByteLength]]).
            //
            // (Size comparison is done manually below instead of using min.)

            // 11. Let fromBlock be arrayBuffer.[[ArrayBufferData]].
            let from_data = array_buffer.backing_store().cast::<u8>();
            // 12. Let toBlock be newBuffer.[[ArrayBufferData]].
            let to_data = new_buffer.backing_store().cast::<u8>();
            // 13. Perform CopyDataBlockBytes(toBlock, 0, fromBlock, 0, copyLength).
            // 14. NOTE: Neither creation of the new Data Block nor copying from the
            // old
            //     Data Block are observable. Implementations reserve the right to
            //     implement this method as a zero-copy move or a realloc.
            let from_byte_length = array_buffer.get_byte_length();
            if new_byte_length <= from_byte_length {
                copy_bytes(to_data, from_data, new_byte_length);
            } else {
                copy_bytes(to_data, from_data, from_byte_length);
                rt::memset(
                    to_data.add(from_byte_length).cast::<rt::c_void>(),
                    0i32,
                    new_byte_length.wrapping_sub(from_byte_length),
                );
            }
            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
            new_buffer
        }
    };
    if matches!(preserve_resizability, PreserveResizability::ToImmutable) {
        result_buffer.make_immutable(isolate);
    }
    // 16. Return newBuffer.
    TaggedObject::from_tagged_impl(result_buffer.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transfer
    /// ArrayBuffer.prototype.transfer([new_length])
    pub unsafe fn ArrayBufferPrototypeTransfer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transfer
        // ArrayBuffer.prototype.transfer([new_length])
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_transfer(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_transfer(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::ArrayBufferTransfer);
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(METHOD_NAME.p().cast(), AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    let new_length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    array_buffer_transfer(
        isolate,
        DirectHandle::from_handle(array_buffer),
        new_length,
        PreserveResizability::PreserveResizability,
        METHOD_NAME.p().cast(),
    )
}

pub static METHOD_NAME: rt::Const<[i8; 31]> = rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transfer"));

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToFixedLength
    /// ArrayBuffer.prototype.transferToFixedLength([new_length])
    pub unsafe fn ArrayBufferPrototypeTransferToFixedLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToFixedLength
        // ArrayBuffer.prototype.transferToFixedLength([new_length])
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_transfer_to_fixed_length(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_transfer_to_fixed_length(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::ArrayBufferTransfer);
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_FIXED_LENGTH_METHOD_NAME.p().cast(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    let new_length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    array_buffer_transfer(
        isolate,
        DirectHandle::from_handle(array_buffer),
        new_length,
        PreserveResizability::ToFixedLength,
        BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_FIXED_LENGTH_METHOD_NAME.p().cast(),
    )
}

pub static BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_FIXED_LENGTH_METHOD_NAME: rt::Const<[i8; 44]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToFixedLength"));

/// https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.grow
/// SharedArrayBuffer.prototype.grow(new_size)
pub unsafe fn builtin_impl_shared_array_buffer_prototype_grow(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"SharedArrayBuffer.prototype.grow".p();
    let is_shared = true;
    resize_helper(args, isolate, method_name, is_shared)
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGrow(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.grow
        // SharedArrayBuffer.prototype.grow(new_size)
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shared_array_buffer_prototype_grow(args, isolate).ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToImmutable
    pub unsafe fn ArrayBufferPrototypeTransferToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToImmutable
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_transfer_to_immutable(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_transfer_to_immutable(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::ArrayBufferTransfer);
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !is_js_array_buffer(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_IMMUTABLE_METHOD_NAME.p().cast(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let array_buffer = cast::<JSArrayBuffer, JSAny, _, Handle_2<JSArrayBuffer>>(args.receiver());
    let new_length = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    array_buffer_transfer(
        isolate,
        DirectHandle::from_handle(array_buffer),
        new_length,
        PreserveResizability::ToImmutable,
        BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_IMMUTABLE_METHOD_NAME.p().cast(),
    )
}

pub static BUILTIN_IMPL_ARRAY_BUFFER_PROTOTYPE_TRANSFER_TO_IMMUTABLE_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToImmutable"));

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.sliceToImmutable
    pub unsafe fn ArrayBufferPrototypeSliceToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.sliceToImmutable
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_buffer_prototype_slice_to_immutable(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_buffer_prototype_slice_to_immutable(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"ArrayBuffer.prototype.sliceToImmutable".p();
    slice_helper(args, isolate, method_name, false, true)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_arraybuffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
