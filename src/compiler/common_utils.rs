// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-utils.cc

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded, String};

/// Concatenates {left} and {right}. The result is fairly similar to creating a
/// new ConsString with {left} and {right} and then flattening it, which we don't
/// do because String::flatten does not support background threads. Rather than
/// implementing a full String::flatten for background threads, we preferred to
/// implement this Concatenate function, which, unlike String::flatten, doesn't
/// need to replace ConsStrings by ThinStrings.
pub unsafe fn concatenate_strings(
    left: Handle<String>,
    right: Handle<String>,
    broker: *mut JSHeapBroker,
) -> MaybeHandle<String> {
    SynchronizationPointSupport::block_if_requested(
        SynchronizationPointSupport::get(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ConcurrentConcatenateStrings".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
    if String::length(left.arrow().arrow()) == 0 {
        return MaybeHandle::from_handle::<String>(right);
    }
    if String::length(right.arrow().arrow()) == 0 {
        return MaybeHandle::from_handle::<String>(left);
    }
    if String::length(left.arrow().arrow()).wrapping_add(String::length(right.arrow().arrow())) > String::MAX_LENGTH {
        return MaybeHandle::new();
    }
    // Repeated concatenations have a quadratic cost (eg, "s+=a;s+=b;s+=c;...").
    // Rather than doing static analysis to determine how many concatenations we
    // there are and how many uses the result of each concatenation have, we
    // generate ConsString when the result of the concatenation would have more
    // than {kConstantStringFlattenMaxSize} characters, and flattened SeqString
    // otherwise.
    // TODO(dmercadier): ideally, we would like to get rid of this constant, and
    // always flatten. This requires some care to avoid the quadratic worst-case.
    let constant_string_flatten_max_size: i32 = 100;
    let length = String::length(left.arrow().arrow()).wrapping_add(String::length(right.arrow().arrow())) as i32;
    if length > constant_string_flatten_max_size {
        // It's also important that we don't call NewConsString on a background
        // thread with a total string length shorter than ConsString::MIN_LENGTH, as
        // that code path won't handle ThinStrings. If we're on a background thread,
        // we cannot prevent the main thread from turning our strings thin.
        const { assert!(ConsString::MIN_LENGTH <= 100) };
        return MaybeHandle::from_handle::<String>(
            FactoryBase::<LocalFactory>::new_cons_string_left_handle(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>,
                left,
                right,
                AllocationType::Old,
            )
            .to_handle_checked(),
        );
    }
    // If one of the string is not in readonly space, then we need a
    // SharedStringAccessGuardIfNeeded before accessing its content.
    let require_guard =
        SharedStringAccessGuardIfNeeded::is_needed_string(left.deref(), JSHeapBroker::local_isolate_or_isolate(broker))
            || SharedStringAccessGuardIfNeeded::is_needed_string(
                right.deref(),
                JSHeapBroker::local_isolate_or_isolate(broker),
            );
    // Check string representation of both strings. This does not require the
    // SharedStringAccessGuardIfNeeded as the representation is stable.
    let result_is_one_byte_string = String::is_one_byte_representation(left.arrow().arrow())
        && String::is_one_byte_representation(right.arrow().arrow());
    if result_is_one_byte_string {
        // {left} and {right} are 1-byte ==> the result will be 1-byte.
        // Note that we need a canonical handle, because some callers
        // (JSNativeContextSpecialization) use the handle's address,
        //  which is meaningless if the handle isn't canonical.
        let flat = JSHeapBroker::canonical_persistent_handle_handle::<SeqOneByteString>(
            broker,
            FactoryBase::<LocalFactory>::new_raw_one_byte_string(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>,
                length as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        rt::object!(
            access_guard = SharedStringAccessGuardIfNeeded::construct(if require_guard {
                JSHeapBroker::local_isolate_or_isolate(broker)
            } else {
                std::ptr::null_mut::<LocalIsolate>()
            })
        );
        String::write_to_flat_with_access_guard::<u8>(
            left.deref(),
            SeqOneByteString::get_chars_with_access_guard(flat.arrow().arrow(), no_gc, access_guard),
            0,
            String::length(left.arrow().arrow()),
            access_guard,
        );
        String::write_to_flat_with_access_guard::<u8>(
            right.deref(),
            SeqOneByteString::get_chars_with_access_guard(flat.arrow().arrow(), no_gc, access_guard)
                .offset(String::length(left.arrow().arrow()) as isize),
            0,
            String::length(right.arrow().arrow()),
            access_guard,
        );
        return MaybeHandle::from_handle::<SeqOneByteString>(flat);
    }
    // One (or both) of {left} and {right} is 2-byte ==> the result will be
    // 2-byte.
    let flat = JSHeapBroker::canonical_persistent_handle_handle::<SeqTwoByteString>(
        broker,
        FactoryBase::<LocalFactory>::new_raw_two_byte_string(
            LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>,
            length as u32,
            AllocationType::Old,
            AllocationHint::new(),
        )
        .to_handle_checked(),
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    rt::object!(
        access_guard = SharedStringAccessGuardIfNeeded::construct(if require_guard {
            JSHeapBroker::local_isolate_or_isolate(broker)
        } else {
            std::ptr::null_mut::<LocalIsolate>()
        })
    );
    String::write_to_flat_with_access_guard::<u16>(
        left.deref(),
        SeqTwoByteString::get_chars_with_access_guard(flat.arrow().arrow(), no_gc, access_guard),
        0,
        String::length(left.arrow().arrow()),
        access_guard,
    );
    String::write_to_flat_with_access_guard::<u16>(
        right.deref(),
        SeqTwoByteString::get_chars_with_access_guard(flat.arrow().arrow(), no_gc, access_guard)
            .offset(String::length(left.arrow().arrow()) as isize),
        0,
        String::length(right.arrow().arrow()),
        access_guard,
    );
    MaybeHandle::from_handle::<SeqTwoByteString>(flat)
}
