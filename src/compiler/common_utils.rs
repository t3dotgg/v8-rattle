// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-utils.cc

use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_String_;
use crate::src::handles::maybe_handles::MaybeHandle_String_;
use crate::src::heap::factory_base::FactoryBase_LocalFactory;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded, String_};

// Concatenates {left} and {right}. The result is fairly similar to creating a
// new ConsString with {left} and {right} and then flattening it, which we don't
// do because String::Flatten does not support background threads. Rather than
// implementing a full String::Flatten for background threads, we preferred to
// implement this Concatenate function, which, unlike String::Flatten, doesn't
// need to replace ConsStrings by ThinStrings.
pub unsafe fn ConcatenateStrings(
    left: Handle_String_,
    right: Handle_String_,
    broker: *mut JSHeapBroker,
) -> MaybeHandle_String_ {
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"ConcurrentConcatenateStrings".as_ptr(), __size_: 28 },
    );
    if String_::length(left.op_arrow().op_arrow()) == 0 {
        return MaybeHandle_String_::new_String_(right);
    }
    if String_::length(right.op_arrow().op_arrow()) == 0 {
        return MaybeHandle_String_::new_String_(left);
    }
    if String_::length(left.op_arrow().op_arrow()).wrapping_add(String_::length(right.op_arrow().op_arrow()))
        > String_::kMaxLength
    {
        return MaybeHandle_String_::new();
    }
    // Repeated concatenations have a quadratic cost (eg, "s+=a;s+=b;s+=c;...").
    // Rather than doing static analysis to determine how many concatenations we
    // there are and how many uses the result of each concatenation have, we
    // generate ConsString when the result of the concatenation would have more
    // than {kConstantStringFlattenMaxSize} characters, and flattened SeqString
    // otherwise.
    // TODO(dmercadier): ideally, we would like to get rid of this constant, and
    // always flatten. This requires some care to avoid the quadratic worst-case.
    let kConstantStringFlattenMaxSize: i32 = 100;
    let length =
        String_::length(left.op_arrow().op_arrow()).wrapping_add(String_::length(right.op_arrow().op_arrow())) as i32;
    if length > kConstantStringFlattenMaxSize {
        // It's also important that we don't call NewConsString on a background
        // thread with a total string length shorter than ConsString::kMinLength, as
        // that code path won't handle ThinStrings. If we're on a background thread,
        // we cannot prevent the main thread from turning our strings thin.
        return MaybeHandle_String_::new_String_(
            FactoryBase_LocalFactory::NewConsString_Handle(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase_LocalFactory,
                left,
                right,
                allocation_type::kOld,
            )
            .ToHandleChecked(),
        );
    }
    // If one of the string is not in readonly space, then we need a
    // SharedStringAccessGuardIfNeeded before accessing its content.
    let require_guard: bool = SharedStringAccessGuardIfNeeded::IsNeeded_Tagged_String__LocalIsolate_ptr(
        left.op_deref(),
        JSHeapBroker::local_isolate_or_isolate(broker),
    ) || SharedStringAccessGuardIfNeeded::IsNeeded_Tagged_String__LocalIsolate_ptr(
        right.op_deref(),
        JSHeapBroker::local_isolate_or_isolate(broker),
    );
    // Check string representation of both strings. This does not require the
    // SharedStringAccessGuardIfNeeded as the representation is stable.
    let result_is_one_byte_string: bool = String_::IsOneByteRepresentation(left.op_arrow().op_arrow())
        && String_::IsOneByteRepresentation(right.op_arrow().op_arrow());
    if result_is_one_byte_string {
        // {left} and {right} are 1-byte ==> the result will be 1-byte.
        // Note that we need a canonical handle, because some callers
        // (JSNativeContextSpecialization) use the handle's address,
        //  which is meaningless if the handle isn't canonical.
        let flat = JSHeapBroker::CanonicalPersistentHandle_SeqOneByteString(
            broker,
            FactoryBase_LocalFactory::NewRawOneByteString(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase_LocalFactory,
                length as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(
            &raw mut access_guard,
            if require_guard {
                JSHeapBroker::local_isolate_or_isolate(broker)
            } else {
                std::ptr::null_mut::<LocalIsolate>()
            },
        );
        let _access_guard = rt::guard(&raw mut access_guard);
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
            left.op_deref(),
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                flat.op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            ),
            0,
            String_::length(left.op_arrow().op_arrow()),
            &raw const access_guard,
        );
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
            right.op_deref(),
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                flat.op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            )
            .offset(String_::length(left.op_arrow().op_arrow()) as isize),
            0,
            String_::length(right.op_arrow().op_arrow()),
            &raw const access_guard,
        );
        return MaybeHandle_String_::new_SeqOneByteString(flat);
    }
    // One (or both) of {left} and {right} is 2-byte ==> the result will be
    // 2-byte.
    let flat = JSHeapBroker::CanonicalPersistentHandle_SeqTwoByteString(
        broker,
        FactoryBase_LocalFactory::NewRawTwoByteString(
            LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase_LocalFactory,
            length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
    SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(
        &raw mut access_guard,
        if require_guard {
            JSHeapBroker::local_isolate_or_isolate(broker)
        } else {
            std::ptr::null_mut::<LocalIsolate>()
        },
    );
    let _access_guard_2 = rt::guard(&raw mut access_guard);
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        left.op_deref(),
        SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            flat.op_arrow().op_arrow(),
            no_gc,
            &raw const access_guard,
        ),
        0,
        String_::length(left.op_arrow().op_arrow()),
        &raw const access_guard,
    );
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        right.op_deref(),
        SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            flat.op_arrow().op_arrow(),
            no_gc,
            &raw const access_guard,
        )
        .offset(String_::length(left.op_arrow().op_arrow()) as isize),
        0,
        String_::length(right.op_arrow().op_arrow()),
        &raw const access_guard,
    );
    MaybeHandle_String_::new_SeqTwoByteString(flat)
}
