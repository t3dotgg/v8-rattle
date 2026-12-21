// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/math-random.cc, src/numbers/math-random.h

use crate::src::base::logging::check;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::pod_array::PodArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandom {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandomState {
    pub s0: usize,
    pub s1: usize,
}

impl MathRandom {
    pub unsafe fn initialize_and_maybe_refill_cache_plain(p0: *mut Isolate, p1: usize) -> usize {
        Self::initialize_and_maybe_refill_cache(Ptr::new(p0), p1)
    }

    pub const CACHE_SIZE: i32 = 64;
}

/// Use RefillCache on 32-bit architecture since CSA/Torque can't generate
/// code operating with 64-bit values.
pub const USE_REFILL_CACHE: bool = SYSTEM_POINTER_SIZE == 4;

impl MathRandom {
    pub unsafe fn initialize_context(isolate: Ptr<Isolate>, native_context: DirectHandle<Context>) {
        let pod = <DirectHandle<PodArray<MathRandomState>>>::from_handle(PodArray::<MathRandomState>::make(
            isolate,
            1,
            AllocationType::Old,
        ));
        native_context.set_math_random_state(Tagged::from_tagged(pod.deref()));
        Self::reset_context(native_context.deref());
        if USE_REFILL_CACHE {
            let cache = cast::<FixedDoubleArray, FixedArrayBase, _, Handle_2<FixedDoubleArray>>(
                isolate.factory().new_fixed_double_array(Self::CACHE_SIZE as u32, AllocationType::Young),
            );
            for i in 0..Self::CACHE_SIZE {
                cache.set(i as u32, 0.0);
            }
            native_context.set_math_random_cache(TaggedUnion::from_tagged(cache.deref()));
        } else {
            native_context.set_math_random_cache(TaggedUnion::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ));
        }
    }

    pub unsafe fn reset_context(native_context: Tagged<Context>) {
        native_context.set_math_random_index(Smi::zero());
        let state = MathRandomState { s0: 0, s1: 0 };
        cast::<PodArray<MathRandomState>, ByteArray, _, Tagged<PodArray<MathRandomState>>>(
            native_context.math_random_state(),
        )
        .set(0, state.p());
    }

    /// Takes native context as a raw Address for ExternalReference usage.
    /// Returns a tagged Smi as a raw Address.
    pub unsafe fn initialize_and_maybe_refill_cache(isolate: Ptr<Isolate>, raw_native_context: usize) -> usize {
        let native_context = cast::<Context, Object, _, Tagged<Context>>(TaggedObject::with_usize(raw_native_context));
        let pod = cast::<PodArray<MathRandomState>, ByteArray, _, Tagged<PodArray<MathRandomState>>>(
            native_context.math_random_state(),
        );
        let mut state = pod.get_math_random_state(0);
        // Initialize state if not yet initialized. If a fixed random seed was
        // requested, use it to reset our state the first time a script asks for
        // random numbers in this context. This ensures the script sees a consistent
        // sequence.
        if state.s0 == 0 && state.s1 == 0 {
            let mut seed: usize = 0;
            if V8_FLAGS.random_seed.to_value() != 0 {
                seed = V8_FLAGS.random_seed.to_value() as usize;
            } else {
                isolate.random_number_generator().next_bytes(seed.p().cast(), size_of::<usize>());
            }
            state.s0 = RandomNumberGenerator::murmur_hash3(seed);
            state.s1 = RandomNumberGenerator::murmur_hash3(!seed);
            check!(state.s0 != 0 || state.s1 != 0, c"state.s0 != 0 || state.s1 != 0");
        }
        if !USE_REFILL_CACHE {
            pod.set(0, state.p());
            return Smi::zero().ptr();
        }
        let cache = cast::<FixedDoubleArray, Union<Undefined, FixedDoubleArray>, _, Tagged<FixedDoubleArray>>(
            native_context.math_random_cache(),
        );
        // Create random numbers.
        let mut i = Self::CACHE_SIZE - 1;
        while i >= 0 {
            // Generate random numbers using xorshift128+.
            let random = RandomNumberGenerator::xor_shift128(state.s0.p(), state.s1.p());
            cache.set(i as u32, RandomNumberGenerator::to_double(random));
            i -= 1;
        }
        pod.set(0, state.p());
        let new_index = Smi::from_int(Self::CACHE_SIZE);
        native_context.set_math_random_index(new_index);
        new_index.ptr()
    }
}
