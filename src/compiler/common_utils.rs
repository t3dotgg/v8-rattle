// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-utils.cc

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::string::{
    ConsString, SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded, String_,
};

/// Concatenates {left} and {right}. The result is fairly similar to creating a
/// new ConsString with {left} and {right} and then flattening it, which we don't
/// do because String::Flatten does not support background threads. Rather than
/// implementing a full String::Flatten for background threads, we preferred to
/// implement this Concatenate function, which, unlike String::Flatten, doesn't
/// need to replace ConsStrings by ThinStrings.
pub unsafe fn ConcatenateStrings(
    left: Handle<String_>,
    right: Handle<String_>,
    broker: *mut JSHeapBroker,
) -> MaybeHandle<String_> {
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ConcurrentConcatenateStrings".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
    );
    if String_::length(left.internal_op_arrow_const_e867b().op_arrow()) == 0 {
        return MaybeHandle::<String_>::new_T_39::<String_>(right);
    }
    if String_::length(right.internal_op_arrow_const_e867b().op_arrow()) == 0 {
        return MaybeHandle::<String_>::new_T_39::<String_>(left);
    }
    if String_::length(left.internal_op_arrow_const_e867b().op_arrow())
        .wrapping_add(String_::length(right.internal_op_arrow_const_e867b().op_arrow()))
        > String_::kMaxLength
    {
        return MaybeHandle::<String_>::new();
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
    let length = String_::length(left.internal_op_arrow_const_e867b().op_arrow())
        .wrapping_add(String_::length(right.internal_op_arrow_const_e867b().op_arrow())) as i32;
    if length > kConstantStringFlattenMaxSize {
        // It's also important that we don't call NewConsString on a background
        // thread with a total string length shorter than ConsString::kMinLength, as
        // that code path won't handle ThinStrings. If we're on a background thread,
        // we cannot prevent the main thread from turning our strings thin.
        const { assert!(ConsString::kMinLength <= 100) };
        return MaybeHandle::<String_>::new_T_39::<String_>(FactoryBase::<LocalFactory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_fb17b(LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>, left, right, allocation_type::kOld).ToHandleChecked());
    }
    // If one of the string is not in readonly space, then we need a
    // SharedStringAccessGuardIfNeeded before accessing its content.
    let require_guard = SharedStringAccessGuardIfNeeded::IsNeeded_Tagged_String__LocalIsolate_ptr(
        left.internal_op_deref_const_a21ff(),
        JSHeapBroker::local_isolate_or_isolate(broker),
    ) || SharedStringAccessGuardIfNeeded::IsNeeded_Tagged_String__LocalIsolate_ptr(
        right.internal_op_deref_const_a21ff(),
        JSHeapBroker::local_isolate_or_isolate(broker),
    );
    // Check string representation of both strings. This does not require the
    // SharedStringAccessGuardIfNeeded as the representation is stable.
    let result_is_one_byte_string = String_::IsOneByteRepresentation(left.internal_op_arrow_const_e867b().op_arrow())
        && String_::IsOneByteRepresentation(right.internal_op_arrow_const_e867b().op_arrow());
    if result_is_one_byte_string {
        // {left} and {right} are 1-byte ==> the result will be 1-byte.
        // Note that we need a canonical handle, because some callers
        // (JSNativeContextSpecialization) use the handle's address,
        //  which is meaningless if the handle isn't canonical.
        let flat = JSHeapBroker::CanonicalPersistentHandle_325::<SeqOneByteString>(
            broker,
            FactoryBase::<LocalFactory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_9e39e(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>,
                length as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(
            access_guard,
            if require_guard {
                JSHeapBroker::local_isolate_or_isolate(broker)
            } else {
                std::ptr::null_mut::<LocalIsolate>()
            },
        );
        let _access_guard = rt::guard(access_guard);
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
            left.internal_op_deref_const_a21ff(),
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                flat.internal_op_arrow_const_e867b().op_arrow(),
                no_gc,
                access_guard,
            ),
            0,
            String_::length(left.internal_op_arrow_const_e867b().op_arrow()),
            access_guard,
        );
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
            right.internal_op_deref_const_a21ff(),
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                flat.internal_op_arrow_const_e867b().op_arrow(),
                no_gc,
                access_guard,
            )
            .offset(String_::length(left.internal_op_arrow_const_e867b().op_arrow()) as isize),
            0,
            String_::length(right.internal_op_arrow_const_e867b().op_arrow()),
            access_guard,
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(flat);
    }
    // One (or both) of {left} and {right} is 2-byte ==> the result will be
    // 2-byte.
    let flat = JSHeapBroker::CanonicalPersistentHandle_325::<SeqTwoByteString>(
        broker,
        FactoryBase::<LocalFactory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_be620(
            LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(broker)) as *mut FactoryBase<LocalFactory>,
            length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
    SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(
        access_guard,
        if require_guard {
            JSHeapBroker::local_isolate_or_isolate(broker)
        } else {
            std::ptr::null_mut::<LocalIsolate>()
        },
    );
    let _access_guard_2 = rt::guard(access_guard);
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        left.internal_op_deref_const_a21ff(),
        SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            flat.internal_op_arrow_const_e867b().op_arrow(),
            no_gc,
            access_guard,
        ),
        0,
        String_::length(left.internal_op_arrow_const_e867b().op_arrow()),
        access_guard,
    );
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        right.internal_op_deref_const_a21ff(),
        SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            flat.internal_op_arrow_const_e867b().op_arrow(),
            no_gc,
            access_guard,
        )
        .offset(String_::length(left.internal_op_arrow_const_e867b().op_arrow()) as isize),
        0,
        String_::length(right.internal_op_arrow_const_e867b().op_arrow()),
        access_guard,
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(flat)
}
