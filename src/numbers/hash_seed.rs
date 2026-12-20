// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/hash-seed-inl.h, src/numbers/hash-seed.cc, src/numbers/hash-seed.h

use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::Heap};

/// A lightweight view over the hash_seed ByteArray in read-only roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeed {
    /// Pointer into the Data overlaying the ByteArray data (either
    /// points to read-only roots or to DEFAULT_DATA).
    pub data: *const HashSeedData,
}

/// The ReadOnlyRoots::hash_seed() byte array can be interpreted
/// as a HashSeed::Data struct.
/// Since this maps over either the read-only roots or over a static byte
/// array, and in both cases, must be allocated at 8-byte boundaries,
/// we don't use V8_OBJECT here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedData {
    /// meta seed from --hash-seed, 0 = generate at startup
    pub seed: usize,
    /// When V8_USE_DEFAULT_HASHER_SECRET is enabled, these are just
    /// RAPIDHASH_DEFAULT_SECRET. Otherwise they are derived from the seed
    /// using rapidhash_make_secret().
    pub secrets: [usize; HashSeed::SECRETS_COUNT as usize],
}

impl HashSeed {
    pub const SECRETS_COUNT: i32 = 3;

    #[inline]
    pub unsafe fn new(data: *const HashSeedData) -> Self { Self { data } }
}

const _: () = assert!(align_of::<HashSeedData>() == align_of::<usize>());

impl HashSeed {
    #[inline]
    pub unsafe fn from_isolate(isolate: *mut Isolate) -> Self {
        Self::from_read_only_roots(ReadOnlyRoots::from_isolate(isolate))
    }

    #[inline]
    pub unsafe fn from_local_isolate(isolate: *mut LocalIsolate) -> Self {
        Self::from_read_only_roots(ReadOnlyRoots::from_local_isolate(isolate))
    }

    #[inline]
    // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(data) % alignof(HashSeed::Data));
    pub unsafe fn from_read_only_roots(roots: ReadOnlyRoots) -> Self {
        Self { data: HashSeedWrapper::data(roots.hash_seed().base.arrow()) }
    }

    #[inline]
    pub unsafe fn default() -> Self { Self::new(*DEFAULT_DATA.p()) }

    #[inline]
    pub unsafe fn seed(self) -> usize { (*self.data).seed }

    #[inline]
    pub unsafe fn secret(self) -> *const usize { &raw const (*self.data).secrets as *const usize }
}

pub static DEFAULT_SEED: rt::Const<HashSeedData> =
    rt::Const::new(HashSeedData { seed: 0, secrets: [3257665815644502181, 10067880064238660809, 5418857496715711651] });

pub static DEFAULT_DATA: rt::Const<*const HashSeedData> = rt::Const::new(DEFAULT_SEED.p());

impl HashSeed {
    /// Generates a hash seed (from --hash-seed or the RNG) and writes it
    /// together with derived secrets into the isolate's hash_seed in
    /// its read-only roots.
    pub unsafe fn initialize_roots(isolate: *mut Isolate) {
        rt::dcheck!(!Heap::deserialization_complete(Isolate::heap_mut(isolate)));
        let seed: usize = if V8_FLAGS.hash_seed.to_value() == 0 {
            let rnd = RandomNumberGenerator::next_int64(Isolate::random_number_generator(isolate));
            rnd as usize
        } else {
            V8_FLAGS.hash_seed.to_value()
        };
        // Write the seed and derived secrets into the read-only roots
        // HashSeedWrapper.
        let data = UnalignedValueMember::<HashSeedData, 32>::address_mut(
            &raw mut (*ReadOnlyRoots::from_isolate(isolate).hash_seed().base.arrow()).data,
        );
        // Copy from the default seed and just override the meta seed.
        *data = *DEFAULT_SEED.p();
        (*data).seed = seed;
    }
}
