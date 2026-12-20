// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-streams-unittest.cc

use crate::imports::strncpy;
use crate::include::v8_primitive;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::include::v8_script::{
    ChunkEncoding, ExternalSourceStream, FlexibleExternalSourceStream, FlexibleExternalSourceStreamChunk,
    StreamedSourceEncoding,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArray_2, UniquePtrScannerStreamsTestAdvanceMatchAdvanceUntilTest,
    UniquePtrScannerStreamsTestCharacterStreamsTest, UniquePtrScannerStreamsTestCloneCharacterStreamsTest,
    UniquePtrScannerStreamsTestFlexibleStreamCloneAndSeekTest,
    UniquePtrScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest,
    UniquePtrScannerStreamsTestFlexibleStreamLocalBufferOverflowTest,
    UniquePtrScannerStreamsTestFlexibleStreamPastEndTest, UniquePtrScannerStreamsTestRegress523440299Test,
    UniquePtrScannerStreamsTestRegress6377Test, UniquePtrScannerStreamsTestRegress651333Test,
    UniquePtrScannerStreamsTestRegress6836Test, UniquePtrScannerStreamsTestRelocatingCharacterStreamTest,
    UniquePtrScannerStreamsTestRelocatingUnbufferedCharacterStreamTest,
    UniquePtrScannerStreamsTestStreamSizeExceedsMaxBoundsTest,
    UniquePtrScannerStreamsTestTestOverlongAndInvalidSequencesTest,
    UniquePtrScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest,
    UniquePtrScannerStreamsTestUtf8AdvanceUntilTest, UniquePtrScannerStreamsTestUtf8ChunkBoundariesTest,
    UniquePtrScannerStreamsTestUtf8SingleByteChunksTest, UniquePtrScannerStreamsTestUtf8SplitBOMTest,
    UniquePtrScannerStreamsTestUtf8SplitMultiBOMTest, UniquePtrScannerStreamsTestUtf8StreamAsciiOnlyTest,
    UniquePtrScannerStreamsTestUtf8StreamBOMTest, UniquePtrScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::{CharTraitsI8, CharTraitsU16, string};
use crate::lib::vector::{VectorU16Vector, VectorU8Vector, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_gt, cmp_eq_impl_13, cmp_eq_impl_8, cmp_eq_impl_i32_2, cmp_eq_impl_i32_lhs,
    cmp_eq_impl_i8, cmp_eq_impl_i8_2, cmp_eq_impl_u16, cmp_ne_impl_usize, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::vector::{ConstVector, one_byte_vector_with_length};
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::cmp_eq_impl_usize;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_external_string_heap_object};
use crate::src::objects::string::{ExternalString, String};
use crate::src::parsing::scanner::{Scanner, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::strings::unicode::{Utf16, is_line_terminator};
use crate::src::utils::memcopy::mem_move;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u16_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

/// Implement ExternalSourceStream based on const char**.
/// This will take each string as one chunk. The last chunk must be empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSource {
    pub base: ExternalSourceStream,
    pub chunks: vector<ChunkSourceChunk, allocator<ChunkSourceChunk>>,
    pub current: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSourceChunk {
    pub ptr: *const u8,
    pub len: usize,
}

impl ChunkSource {
    #[inline]
    pub unsafe fn from_u16(mut chunks: *mut *const u16) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            chunks: vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::new(),
            current: 0,
        };
        this.base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        loop {
            vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
                &raw mut this.chunks,
                ChunkSourceChunk {
                    ptr: *chunks as *const u8,
                    len: (size_of::<u16>() / size_of::<u8>()).wrapping_mul(CharTraitsU16::length(*chunks)),
                },
            );
            chunks = chunks.add(1);
            if (*vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::back_mut(&raw mut this.chunks)).len <= 0 {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn from_i8(mut chunks: *mut *const i8) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            chunks: vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::new(),
            current: 0,
        };
        this.base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        loop {
            vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
                &raw mut this.chunks,
                ChunkSourceChunk {
                    ptr: *chunks as *const u8,
                    len: size_of::<i8>() / size_of::<u8>() * CharTraitsI8::length_2(*chunks),
                },
            );
            chunks = chunks.add(1);
            if (*vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::back_mut(&raw mut this.chunks)).len <= 0 {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn from_str(mut chunks: *const i8) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            chunks: vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::new(),
            current: 0,
        };
        this.base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        loop {
            vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
                &raw mut this.chunks,
                ChunkSourceChunk { ptr: chunks as *const u8, len: rt::strlen(chunks) },
            );
            chunks = chunks.add(rt::strlen(chunks).wrapping_add(1));
            if (*vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::back_mut(&raw mut this.chunks)).len <= 0 {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn with_data(data: *const u8, char_size: usize, len: usize, extra_chunky: bool) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            chunks: vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::new(),
            current: 0,
        };
        this.base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        // If extra_chunky, we'll use increasingly large chunk sizes.  If not, we'll
        // have a single chunk of full length. Make sure that chunks are always
        // aligned to char-size though.
        let mut chunk_size: usize = if extra_chunky { char_size } else { len };
        let mut i: usize = 0;
        while i < len {
            vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
                &raw mut this.chunks,
                ChunkSourceChunk { ptr: data.add(i), len: chunk_size.min(len.wrapping_sub(i)) },
            );
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(char_size);
        }
        vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
            &raw mut this.chunks,
            ChunkSourceChunk { ptr: std::ptr::null::<u8>(), len: 0 },
        );
        this
    }

    #[inline]
    pub unsafe fn from_u8(chunks: *const VectorU8Vector) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            chunks: vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::new(),
            current: 0,
        };
        this.base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        for c in rt::each(VectorU8Vector::begin(chunks).__i, VectorU8Vector::end(chunks).__i) {
            vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
                &raw mut this.chunks,
                ChunkSourceChunk {
                    ptr: vector::<u8, allocator<u8>>::data(c),
                    len: vector::<u8, allocator<u8>>::size(c),
                },
            );
        }
        vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::push_back_move(
            &raw mut this.chunks,
            ChunkSourceChunk { ptr: std::ptr::null::<u8>(), len: 0 },
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CHUNK_SOURCE_VTABLE);
        vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::destroy(&raw mut (*this).chunks);
        ExternalSourceStream::destroy(this as *mut ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        let v = (*this).current;
        (*this).current = v.wrapping_add(1);
        let next = vector::<ChunkSourceChunk, allocator<ChunkSourceChunk>>::index_mut(&raw mut (*this).chunks, v);
        let chunk = rt::operator_new_array(rt::array_size::<u8>((*next).len, 0)) as *mut u8;
        if (*next).len > 0 {
            mem_move(chunk as *mut rt::c_void, (*next).ptr as *const rt::c_void, (*next).len);
        }
        *src = chunk;
        (*next).len
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkSourceVtable {
    pub destroy: unsafe fn(*mut ChunkSource),
    pub delete: unsafe fn(*mut ChunkSource),
    pub get_more_data: unsafe fn(*mut ChunkSource, *mut *const u8) -> usize,
}

impl rt::Destroy for ChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ChunkSource) { ChunkSource::destroy(this) }
}

pub static CHUNK_SOURCE_VTABLE: rt::Const<(rt::VTable<ChunkSourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChunkSourceVtable {
        destroy: ChunkSource::destroy,
        delete: |p0| unsafe {
            ChunkSource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_more_data: ChunkSource::get_more_data,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSource {
    pub base: FlexibleExternalSourceStream,
    pub chunks: vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    pub current: usize,
}

impl FlexibleChunkSource {
    #[inline]
    pub unsafe fn new(
        chunks: *mut vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    ) -> Self {
        let mut this = Self {
            base: FlexibleExternalSourceStream::new(),
            chunks: vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new_move(
                chunks,
            ),
            current: 0,
        };
        this.base.base.vptr = rt::table!(FLEXIBLE_CHUNK_SOURCE_VTABLE);
        if vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::empty(
            &raw const this.chunks,
        ) || (*vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::back_mut(
            &raw mut this.chunks,
        ))
        .length_in_characters
            > 0
        {
            vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
                &raw mut this.chunks,
                &mut FlexibleExternalSourceStreamChunk::new(
                    std::ptr::null::<u8>(),
                    if vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::empty(
                        &raw const this.chunks,
                    ) {
                        0
                    } else {
                        FlexibleExternalSourceStreamChunk::end_position(vector::<
                            FlexibleExternalSourceStreamChunk,
                            allocator<FlexibleExternalSourceStreamChunk>,
                        >::back_mut(
                            &raw mut this.chunks
                        ))
                    },
                    0,
                    ChunkEncoding::OneByte,
                ),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FLEXIBLE_CHUNK_SOURCE_VTABLE);
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::destroy(
            &raw mut (*this).chunks,
        );
        FlexibleExternalSourceStream::destroy(this as *mut FlexibleExternalSourceStream);
    }

    #[inline]
    pub unsafe fn get_next_chunk(this: *mut Self) -> FlexibleExternalSourceStreamChunk {
        let v = (*this).current;
        (*this).current = v.wrapping_add(1);
        *vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::index_mut(
            &raw mut (*this).chunks,
            v,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleChunkSourceVtable {
    pub destroy: unsafe fn(*mut FlexibleChunkSource),
    pub delete: unsafe fn(*mut FlexibleChunkSource),
    pub get_next_chunk: unsafe fn(*mut FlexibleChunkSource) -> FlexibleExternalSourceStreamChunk,
}

impl rt::Destroy for FlexibleChunkSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlexibleChunkSource) { FlexibleChunkSource::destroy(this) }
}

pub static FLEXIBLE_CHUNK_SOURCE_VTABLE: rt::Const<(rt::VTable<FlexibleChunkSourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlexibleChunkSourceVtable {
            destroy: FlexibleChunkSource::destroy,
            delete: |p0| unsafe {
                FlexibleChunkSource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_next_chunk: FlexibleChunkSource::get_next_chunk,
        },
    },));

/// Checks that Lock() / Unlock() pairs are balanced. Not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockChecker {
    pub lock_depth: i32,
}

impl LockChecker {
    #[inline]
    pub unsafe fn new() -> Self { Self { lock_depth: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        check_eq!(0, (*this).lock_depth, c"0 == lock_depth_");
    }

    #[inline]
    pub unsafe fn lock(this: *const Self) {
        (*(this as *mut Self)).lock_depth = (*(this as *mut Self)).lock_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn unlock(this: *const Self) {
        check_gt!((*(this as *mut Self)).lock_depth, 0, c"lock_depth_ > 0");
        (*(this as *mut Self)).lock_depth = (*(this as *mut Self)).lock_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn is_locked(this: *const Self) -> bool { (*(this as *mut Self)).lock_depth > 0 }

    #[inline]
    pub unsafe fn lock_depth(this: *const Self) -> i32 { (*(this as *mut Self)).lock_depth }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResource {
    pub base_external_string_resource: ExternalStringResource,
    pub base_lock_checker: LockChecker,
    pub data: *mut u16,
    pub length: usize,
}

impl TestExternalResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LockChecker::destroy(&raw mut (*this).base_lock_checker);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *mut u16, length: i32) -> Self {
        let mut this = Self {
            base_external_string_resource: ExternalStringResource::new(),
            base_lock_checker: LockChecker::new(),
            data,
            length: length as usize,
        };
        this.base_external_string_resource.base.vptr = rt::table!(TEST_EXTERNAL_RESOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 {
        check!(LockChecker::is_locked(&raw const (*this).base_lock_checker), c"IsLocked()");
        (*this).data
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn lock(this: *const Self) { LockChecker::lock(&raw const (*this).base_lock_checker); }

    #[inline]
    pub unsafe fn unlock(this: *const Self) { LockChecker::unlock(&raw const (*this).base_lock_checker); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalResourceVtable {
    pub destroy: unsafe fn(*mut TestExternalResource),
    pub delete: unsafe fn(*mut TestExternalResource),
    pub is_cacheable: unsafe fn(*const TestExternalResource) -> bool,
    pub unaccount: unsafe fn(*mut TestExternalResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestExternalResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestExternalResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestExternalResource),
    pub lock: unsafe fn(*const TestExternalResource),
    pub unlock: unsafe fn(*const TestExternalResource),
    pub data: unsafe fn(*const TestExternalResource) -> *const u16,
    pub length: unsafe fn(*const TestExternalResource) -> usize,
}

impl rt::Destroy for TestExternalResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalResource) { TestExternalResource::destroy(this) }
}

pub static TEST_EXTERNAL_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestExternalResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestExternalResourceVtable {
            destroy: TestExternalResource::destroy,
            delete: |p0| unsafe {
                TestExternalResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: TestExternalResource::is_cacheable,
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: TestExternalResource::lock,
            unlock: TestExternalResource::unlock,
            data: TestExternalResource::data,
            length: TestExternalResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResource {
    pub base_external_one_byte_string_resource: ExternalOneByteStringResource,
    pub base_lock_checker: LockChecker,
    pub data: *const i8,
    pub length: usize,
}

impl TestExternalOneByteResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LockChecker::destroy(&raw mut (*this).base_lock_checker);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self {
            base_external_one_byte_string_resource: ExternalOneByteStringResource::new(),
            base_lock_checker: LockChecker::new(),
            data,
            length,
        };
        this.base_external_one_byte_string_resource.base.vptr = rt::table!(TEST_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 {
        check!(LockChecker::is_locked(&raw const (*this).base_lock_checker), c"IsLocked()");
        (*this).data
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn lock(this: *const Self) { LockChecker::lock(&raw const (*this).base_lock_checker); }

    #[inline]
    pub unsafe fn unlock(this: *const Self) { LockChecker::unlock(&raw const (*this).base_lock_checker); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestExternalOneByteResourceVtable {
    pub destroy: unsafe fn(*mut TestExternalOneByteResource),
    pub delete: unsafe fn(*mut TestExternalOneByteResource),
    pub is_cacheable: unsafe fn(*const TestExternalOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestExternalOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestExternalOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestExternalOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestExternalOneByteResource),
    pub lock: unsafe fn(*const TestExternalOneByteResource),
    pub unlock: unsafe fn(*const TestExternalOneByteResource),
    pub data: unsafe fn(*const TestExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestExternalOneByteResource) -> usize,
}

impl rt::Destroy for TestExternalOneByteResource {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestExternalOneByteResource) { TestExternalOneByteResource::destroy(this) }
}

pub static TEST_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestExternalOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestExternalOneByteResourceVtable {
            destroy: TestExternalOneByteResource::destroy,
            delete: |p0| unsafe {
                TestExternalOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: TestExternalOneByteResource::is_cacheable,
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: TestExternalOneByteResource::lock,
            unlock: TestExternalOneByteResource::unlock,
            data: TestExternalOneByteResource::data,
            length: TestExternalOneByteResource::length,
        },
    },));

/// A test string with all lengths of utf-8 encodings.
/// 3x ascii again.
pub static UNICODE_UTF8: rt::Const<[i8; 16]> =
    rt::Const::new([97, 98, 99, -61, -92, -30, -88, -96, -16, -97, -110, -87, 100, 101, 102, 0]);

pub static UNICODE_UCS2: rt::Const<[u16; 11]> =
    rt::Const::new([97, 98, 99, 228, 10784, 55357, 56489, 100, 101, 102, 0]);

pub unsafe fn new_external_two_byte_string_from_resource(
    isolate: *mut isolate::Isolate,
    resource: *mut TestExternalResource,
) -> Handle<String> {
    let factory = isolate::Isolate::factory(isolate);
    // String creation accesses the resource.
    TestExternalResource::lock(resource);
    let uc16_string = Factory::new_external_string_from_two_byte(factory, resource as *mut ExternalStringResource)
        .to_handle_checked();
    TestExternalResource::unlock(resource);
    uc16_string
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut chunks: [*const i8; 4] = [c"abc".as_ptr(), c"def".as_ptr(), c"ghi".as_ptr(), rt::EMPTY.as_ptr()];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
        // Read the data without dying.
        let mut c: u32 = 0;
        loop {
            c = Utf16CharacterStream::advance(stream.arrow());
            if c == Utf16CharacterStream::END_OF_INPUT {
                break;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8StreamAsciiOnly".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 192)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 192), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 192), UniquePtrScannerStreamsTestUtf8StreamAsciiOnlyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8StreamAsciiOnlyTest>, UniquePtrScannerStreamsTestUtf8StreamAsciiOnlyTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamAsciiOnlyTest>::new_scanner_streams_test_utf8_stream_ascii_only_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8StreamAsciiOnlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_ASCII_ONLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8StreamAsciiOnlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_STREAM_ASCII_ONLY_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8StreamAsciiOnlyTestVtable {
        destroy: ScannerStreamsTestUtf8StreamAsciiOnlyTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8StreamAsciiOnlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8StreamAsciiOnlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut chunks: [*const i8; 2] = [c"\xef\xbf\xbf\xef\xbf\xbf".as_ptr(), rt::EMPTY.as_ptr()];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
        // Read the correct character.
        let max = Utf16::MAX_NON_SURROGATE_CHAR_CODE as u16;
        let _cmp = cmp_eq_impl_u16(max, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = cmp_eq_impl_u16(max, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"max == static_cast<uint32_t>(stream->Advance())");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_stream_max_non_surrogate_char_code_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8StreamMaxNonSurrogateCharCode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 206)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 206), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 206), UniquePtrScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest>, UniquePtrScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest>::new_scanner_streams_test_utf8_stream_max_non_surrogate_char_code_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_STREAM_MAX_NON_SURROGATE_CHAR_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTestVtable {
        destroy: ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8StreamMaxNonSurrogateCharCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamBOMTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8StreamBOMTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Construct test string w/ UTF-8 BOM (byte order mark)
        let mut data: [i8; 3 + rt::len(UNICODE_UTF8.p())] =
            [-17, -69, -65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy((&raw mut data as *mut i8).add(3), UNICODE_UTF8.p() as *const i8, rt::len(UNICODE_UTF8.p()));
        let mut chunks: [*const i8; 2] = [&raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
        // Read the data without tripping over the BOM.
        let mut i: usize = 0;
        while *(UNICODE_UCS2.p() as *const u16).add(i) != 0 {
            let _cmp = cmp_eq_impl_u16(
                *(UNICODE_UCS2.p() as *const u16).add(i),
                Utf16CharacterStream::advance(stream.arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
            i = i.wrapping_add(1);
        }
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        // Make sure seek works.
        Utf16CharacterStream::seek(stream.arrow(), 0);
        let _cmp = cmp_eq_impl_u16((*UNICODE_UCS2.p())[0], Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[0] == stream->Advance()");
        Utf16CharacterStream::seek(stream.arrow(), 5);
        let _cmp = cmp_eq_impl_u16((*UNICODE_UCS2.p())[5], Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[5] == stream->Advance()");
        // Try again, but make sure we have to seek 'backwards'.
        while Utf16CharacterStream::END_OF_INPUT != Utf16CharacterStream::advance(stream.arrow()) {
            // Do nothing. We merely advance the stream to the end of its input.
        }
        Utf16CharacterStream::seek(stream.arrow(), 5);
        let _cmp = cmp_eq_impl_u16((*UNICODE_UCS2.p())[5], Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"unicode_ucs2[5] == stream->Advance()");
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_stream_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8StreamBOM".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 220)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 220), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 220), UniquePtrScannerStreamsTestUtf8StreamBOMTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8StreamBOMTest>, UniquePtrScannerStreamsTestUtf8StreamBOMTest>(TestFactoryImpl::<ScannerStreamsTestUtf8StreamBOMTest>::new_scanner_streams_test_utf8_stream_bom_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8StreamBOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8StreamBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8StreamBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_STREAM_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8StreamBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8StreamBOMTestVtable {
        destroy: ScannerStreamsTestUtf8StreamBOMTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8StreamBOMTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8StreamBOMTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitBOMTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8SplitBOMTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Construct chunks with a BOM split into two chunks.
        let mut partial_bom: [i8; 3] = [-17, -69, 0];
        let mut data: [i8; 1 + rt::len(UNICODE_UTF8.p())] = [-65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        strncpy((&raw mut data as *mut i8).add(1), UNICODE_UTF8.p() as *const i8, rt::len(UNICODE_UTF8.p()));
        {
            let mut chunks: [*const i8; 3] =
                [&raw mut partial_bom as *const i8, &raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            // Read the data without tripping over the BOM.
            let mut i: usize = 0;
            while *(UNICODE_UCS2.p() as *const u16).add(i) != 0 {
                let _cmp = cmp_eq_impl_u16(
                    *(UNICODE_UCS2.p() as *const u16).add(i),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
        }
        // And now with single-byte BOM chunks.
        let mut bom_byte_1: [i8; 2] = [-17, 0];
        let mut bom_byte_2: [i8; 2] = [-69, 0];
        {
            let mut chunks: [*const i8; 4] = [
                &raw mut bom_byte_1 as *const i8,
                &raw mut bom_byte_2 as *const i8,
                &raw mut data as *const i8,
                b"\0\0".as_ptr() as *const i8,
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            // Read the data without tripping over the BOM.
            let mut i: usize = 0;
            while *(UNICODE_UCS2.p() as *const u16).add(i) != 0 {
                let _cmp = cmp_eq_impl_u16(
                    *(UNICODE_UCS2.p() as *const u16).add(i),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[i] == stream->Advance()");
                i = i.wrapping_add(1);
            }
        }
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_split_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Utf8SplitBOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                252,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrScannerStreamsTestUtf8SplitBOMTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestUtf8SplitBOMTest>,
                    UniquePtrScannerStreamsTestUtf8SplitBOMTest,
                >(
                    TestFactoryImpl::<ScannerStreamsTestUtf8SplitBOMTest>::new_scanner_streams_test_utf8_split_bom_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTestUtf8SplitBOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SplitBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SplitBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8SplitBOMTestVtable {
        destroy: ScannerStreamsTestUtf8SplitBOMTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8SplitBOMTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8SplitBOMTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitMultiBOMTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8SplitMultiBOMTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Construct chunks with a split BOM followed by another split BOM.
        let mut chunks: [*const i8; 4] =
            [c"\xef\xbb".as_ptr(), c"\xbf\xef\xbb".as_ptr(), c"\xbf".as_ptr(), rt::EMPTY.as_ptr()];
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
        // Read the data, ensuring we get exactly one of the two BOMs back.
        let _cmp = cmp_eq_impl_i32_2(0xFEFF, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"0xFEFF == stream->Advance()");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
        rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_split_multi_bom_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8SplitMultiBOM".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 288)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 288), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 288), UniquePtrScannerStreamsTestUtf8SplitMultiBOMTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8SplitMultiBOMTest>, UniquePtrScannerStreamsTestUtf8SplitMultiBOMTest>(TestFactoryImpl::<ScannerStreamsTestUtf8SplitMultiBOMTest>::new_scanner_streams_test_utf8_split_multi_bom_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8SplitMultiBOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SplitMultiBOMTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SplitMultiBOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_SPLIT_MULTI_BOM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SplitMultiBOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8SplitMultiBOMTestVtable {
        destroy: ScannerStreamsTestUtf8SplitMultiBOMTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8SplitMultiBOMTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8SplitMultiBOMTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8AdvanceUntilTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test utf-8 advancing until a certain char.

        let line_term = b'\n' as i8;
        let len: usize = rt::len(UNICODE_UTF8.p());
        rt::local!(data, [i8; 17]);
        strncpy(data as *mut i8, UNICODE_UTF8.p() as *const i8, len);
        (*data)[15] = line_term;
        (*data)[16] = 0;
        {
            let mut chunks: [*const i8; 2] = [data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            let res =
                Utf16CharacterStream::advance_until(stream.arrow(), |c0_: i32| is_line_terminator(c0_ as u32)) as i32;
            let _cmp = cmp_eq_impl_i8(line_term, res);
            rt::check!(_cmp, v8_fatal, c"line_term == res");
        }
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_advance_until_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8AdvanceUntil".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 301)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 301), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 301), UniquePtrScannerStreamsTestUtf8AdvanceUntilTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8AdvanceUntilTest>, UniquePtrScannerStreamsTestUtf8AdvanceUntilTest>(TestFactoryImpl::<ScannerStreamsTestUtf8AdvanceUntilTest>::new_scanner_streams_test_utf8_advance_until_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8AdvanceUntilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8AdvanceUntilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8AdvanceUntilTestVtable {
        destroy: ScannerStreamsTestUtf8AdvanceUntilTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8AdvanceUntilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8AdvanceUntilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test if single advance and advanceUntil behave the same

        let mut data: [i8; 5] = [b'a' as i8, b'b' as i8, b'\n' as i8, b'c' as i8, 0];
        {
            let mut chunks: [*const i8; 2] = [&raw mut data as *const i8, b"\0\0".as_ptr() as *const i8];
            rt::scoped!(ChunkSource, chunk_source_a = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream_advance = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source_a.base.base, StreamedSourceEncoding::UTF8)));
            rt::scoped!(ChunkSource, chunk_source_au = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream_advance_until = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source_au.base.base, StreamedSourceEncoding::UTF8)));
            let mut au_c0_ = Utf16CharacterStream::advance_until(stream_advance_until.arrow(), |c0_: i32| {
                is_line_terminator(c0_ as u32)
            }) as i32;
            let mut a_c0_ = b'0' as i32;
            while !is_line_terminator(a_c0_ as u32) {
                a_c0_ = Utf16CharacterStream::advance(stream_advance.arrow()) as i32;
            }
            // Check both advances methods have the same output
            check_eq!(a_c0_, au_c0_, c"a_c0_ == au_c0_");
            // Check if both set the cursor to the correct position by advancing both
            // streams by one character.
            a_c0_ = Utf16CharacterStream::advance(stream_advance.arrow()) as i32;
            au_c0_ = Utf16CharacterStream::advance(stream_advance_until.arrow()) as i32;
            check_eq!(a_c0_, au_c0_, c"a_c0_ == au_c0_");
        }
    }
}

pub static SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_advance_match_advance_until_test_test_info() {
    *SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AdvanceMatchAdvanceUntil".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 324)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 324), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 324), UniquePtrScannerStreamsTestAdvanceMatchAdvanceUntilTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestAdvanceMatchAdvanceUntilTest>, UniquePtrScannerStreamsTestAdvanceMatchAdvanceUntilTest>(TestFactoryImpl::<ScannerStreamsTestAdvanceMatchAdvanceUntilTest>::new_scanner_streams_test_advance_match_advance_until_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestAdvanceMatchAdvanceUntilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestAdvanceMatchAdvanceUntilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_ADVANCE_MATCH_ADVANCE_UNTIL_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestAdvanceMatchAdvanceUntilTestVtable {
        destroy: ScannerStreamsTestAdvanceMatchAdvanceUntilTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestAdvanceMatchAdvanceUntilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestAdvanceMatchAdvanceUntilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test utf-8 advancing until a certain char, crossing chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 4]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer as *mut rt::c_void, UNICODE_UTF8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(1) as *mut rt::c_void,
                (UNICODE_UTF8.p() as *const i8).add(i) as *const rt::c_void,
                len.wrapping_sub(i),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(1)) = b'\n' as i8;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(3)) = 0;
            let mut chunks: [*const i8; 3] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(len).add(2) as *const i8,
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            let res =
                Utf16CharacterStream::advance_until(stream.arrow(), |c0_: i32| is_line_terminator(c0_ as u32)) as i32;
            let _cmp = cmp_eq_impl_i8(*(buffer as *mut i8).add(len.wrapping_add(1)), res);
            rt::check!(_cmp, v8_fatal, c"buffer[len + 1] == res");
        }
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_advance_until_over_chunk_boundaries_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8AdvanceUntilOverChunkBoundaries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 361)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 361), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 361), UniquePtrScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest>, UniquePtrScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest>(TestFactoryImpl::<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest>::new_scanner_streams_test_utf8_advance_until_over_chunk_boundaries_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_ADVANCE_UNTIL_OVER_CHUNK_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestVtable {
        destroy: ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8ChunkBoundariesTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8ChunkBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test utf-8 parsing at chunk boundaries.

        // Split the test string at each byte and pass it to the stream. This way,
        // we'll have a split at each possible boundary.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 3]);
        for i in 1..len {
            // Copy source string into buffer, splitting it at i.
            // Then add three chunks, 0..i-1, i..strlen-1, empty.
            rt::memcpy(buffer as *mut rt::c_void, UNICODE_UTF8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(1) as *mut rt::c_void,
                (UNICODE_UTF8.p() as *const i8).add(i) as *const rt::c_void,
                len.wrapping_sub(i),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(1)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            let mut chunks: [*const i8; 3] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(len).add(2) as *const i8,
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            let mut j: usize = 0;
            while *(UNICODE_UCS2.p() as *const u16).add(j) != 0 {
                let _cmp = cmp_eq_impl_u16(
                    *(UNICODE_UCS2.p() as *const u16).add(j),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_chunk_boundaries_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8ChunkBoundaries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 390)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 390), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 390), UniquePtrScannerStreamsTestUtf8ChunkBoundariesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8ChunkBoundariesTest>, UniquePtrScannerStreamsTestUtf8ChunkBoundariesTest>(TestFactoryImpl::<ScannerStreamsTestUtf8ChunkBoundariesTest>::new_scanner_streams_test_utf8_chunk_boundaries_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8ChunkBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8ChunkBoundariesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8ChunkBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_CHUNK_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8ChunkBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8ChunkBoundariesTestVtable {
        destroy: ScannerStreamsTestUtf8ChunkBoundariesTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8ChunkBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8ChunkBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SingleByteChunksTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestUtf8SingleByteChunksTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Have each byte as a single-byte chunk.
        let len: usize = 15;
        rt::local!(buffer, [i8; rt::len(UNICODE_UTF8.p()) + 4]);
        for i in 1..len.wrapping_sub(1) {
            // Copy source string into buffer, make a single-byte chunk at i.
            rt::memcpy(buffer as *mut rt::c_void, UNICODE_UTF8.p() as *const rt::c_void, i);
            rt::memcpy(
                (buffer as *mut i8).add(i).add(3) as *mut rt::c_void,
                (UNICODE_UTF8.p() as *const i8).add(i).add(1) as *const rt::c_void,
                len.wrapping_sub(i).wrapping_sub(1),
            );
            *(buffer as *mut i8).add(i) = 0;
            *(buffer as *mut i8).add(i + 1) = *(UNICODE_UTF8.p() as *const i8).add(i);
            *(buffer as *mut i8).add(i.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(2)) = 0;
            *(buffer as *mut i8).add(len.wrapping_add(3)) = 0;
            let mut chunks: [*const i8; 4] = [
                buffer as *const i8,
                (buffer as *mut i8).add(i).add(1) as *const i8,
                (buffer as *mut i8).add(i).add(3) as *const i8,
                (buffer as *mut i8).add(len).add(3) as *const i8,
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            let mut j: usize = 0;
            while *(UNICODE_UCS2.p() as *const u16).add(j) != 0 {
                let _cmp = cmp_eq_impl_u16(
                    *(UNICODE_UCS2.p() as *const u16).add(j),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_ucs2[j] == stream->Advance()");
                j = j.wrapping_add(1);
            }
            let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"v8::internal::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
    }
}

pub static SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_utf8_single_byte_chunks_test_test_info() {
    *SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Utf8SingleByteChunks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 420)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 420), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 420), UniquePtrScannerStreamsTestUtf8SingleByteChunksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestUtf8SingleByteChunksTest>, UniquePtrScannerStreamsTestUtf8SingleByteChunksTest>(TestFactoryImpl::<ScannerStreamsTestUtf8SingleByteChunksTest>::new_scanner_streams_test_utf8_single_byte_chunks_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestUtf8SingleByteChunksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestUtf8SingleByteChunksTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestUtf8SingleByteChunksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_UTF8_SINGLE_BYTE_CHUNKS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestUtf8SingleByteChunksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestUtf8SingleByteChunksTestVtable {
        destroy: ScannerStreamsTestUtf8SingleByteChunksTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestUtf8SingleByteChunksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestUtf8SingleByteChunksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

macro_rules! check_equ {
    ($v1:expr, $v2:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_i32($v1, $v2);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_equ;

pub unsafe fn test_character_stream(
    reference: *const i8,
    stream: *mut Utf16CharacterStream,
    length: u32,
    start: u32,
    end: u32,
) {
    // Read streams one char at a time
    let mut i = start;
    while i < end {
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
        check_equ!(
            *reference.offset(i as isize) as i32,
            Utf16CharacterStream::advance(stream) as i32,
            c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())"
        );
        i += 1;
    }
    check_equ!(
        end as i32,
        Utf16CharacterStream::pos(stream) as i32,
        c"static_cast<int>(end) == static_cast<int>(stream->pos())"
    );
    check_equ!(
        Utf16CharacterStream::END_OF_INPUT as i32,
        Utf16CharacterStream::advance(stream) as i32,
        c"static_cast<int>(i::Utf16CharacterStream::kEndOfInput) == static_cast<int>(stream->Advance())"
    );
    check_equ!(
        end.wrapping_add(1) as i32,
        Utf16CharacterStream::pos(stream) as i32,
        c"static_cast<int>(end + 1) == static_cast<int>(stream->pos())"
    );
    Utf16CharacterStream::back(stream);
    // Pushback, re-read, pushback again.
    while i > end / 4 {
        let c0 = *reference.offset((i - 1) as isize) as i32;
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
        Utf16CharacterStream::back(stream);
        i -= 1;
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
        let c1 = Utf16CharacterStream::advance(stream) as i32;
        i = i.wrapping_add(1);
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
        check_eq!(c0, c1, c"c0 == c1");
        Utf16CharacterStream::back(stream);
        i = i.wrapping_sub(1);
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
    }
    // Seek + read streams one char at a time.
    let halfway = end / 2;
    Utf16CharacterStream::seek(
        stream,
        Utf16CharacterStream::pos(stream).wrapping_add(halfway as usize).wrapping_sub(i as usize),
    );
    i = halfway;
    while i < end {
        check_equ!(
            i as i32,
            Utf16CharacterStream::pos(stream) as i32,
            c"static_cast<int>(i) == static_cast<int>(stream->pos())"
        );
        check_equ!(
            *reference.offset(i as isize) as i32,
            Utf16CharacterStream::advance(stream) as i32,
            c"static_cast<int>(reference[i]) == static_cast<int>(stream->Advance())"
        );
        i += 1;
    }
    check_equ!(
        i as i32,
        Utf16CharacterStream::pos(stream) as i32,
        c"static_cast<int>(i) == static_cast<int>(stream->pos())"
    );
    check!(Scanner::is_invalid(Utf16CharacterStream::advance(stream)), c"i::Scanner::IsInvalid(stream->Advance())");
    // Seek back, then seek beyond end of stream.
    Utf16CharacterStream::seek(stream, start as usize);
    if start < length {
        check_equ!(
            Utf16CharacterStream::advance(stream) as i32,
            *reference.offset(start as isize) as i32,
            c"static_cast<int>(stream->Advance()) == static_cast<int>(reference[start])"
        );
    } else {
        check!(Scanner::is_invalid(Utf16CharacterStream::advance(stream)), c"i::Scanner::IsInvalid(stream->Advance())");
    }
    Utf16CharacterStream::seek(stream, length.wrapping_add(5) as usize);
    check!(Scanner::is_invalid(Utf16CharacterStream::advance(stream)), c"i::Scanner::IsInvalid(stream->Advance())");
}

pub unsafe fn test_clone_character_stream(reference: *const i8, stream: *mut Utf16CharacterStream, length: u32) {
    // Test original stream through to the end.
    test_character_stream(reference, stream, length, 0, length);
    // Clone the stream after it completes.
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone = Utf16CharacterStream::clone(stream));
    // Test that the clone through to the end.
    test_character_stream(reference, clone.get(), length, 0, length);
    // Rewind original stream to a third.
    Utf16CharacterStream::seek(stream, (length / 3) as usize);
    // Rewind clone stream to two thirds.
    Utf16CharacterStream::seek(clone.arrow(), (2u32.wrapping_mul(length) / 3) as usize);
    // Test seeking clone didn't affect original stream.
    test_character_stream(reference, stream, length, length / 3, length);
    // Test seeking original stream didn't affect clone.
    test_character_stream(reference, clone.get(), length, 2u32.wrapping_mul(length) / 3, length);
}

pub unsafe fn test_character_streams(one_byte_source: *const i8, length: u32, start: u32, mut end: u32) {
    if end == 0 {
        end = length;
    }
    let isolate = Isolate::get_current() as *mut isolate::Isolate;
    let factory = isolate::Isolate::factory(isolate);
    // 2-byte external string
    rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, uc16_buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
    let two_byte_vector = ConstVector::<u16>::with_data(uc16_buffer.get(), length as i32 as usize);
    {
        for i in 0..length {
            *uc16_buffer.index(i as usize) = *one_byte_source.offset(i as isize) as u16;
        }
        rt::scoped!(TestExternalResource, resource = TestExternalResource::new(uc16_buffer.get(), length as i32));
        let uc16_string = new_external_two_byte_string_from_resource(isolate, &raw mut resource);
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, uc16_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(isolate, uc16_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, uc16_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if is_external_string_heap_object(uc16_string.deref().base) {
            ExternalString::release_resource_for_testing(
                cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(uc16_string).arrow().arrow(),
                isolate,
            );
        }
    }
    // 1-byte external string
    let one_byte_vector = one_byte_vector_with_length(one_byte_source, length as i32 as usize);
    let one_byte_string = FactoryBase::<Factory>::new_string_from_one_byte(
        factory as *mut FactoryBase<Factory>,
        one_byte_vector,
        AllocationType::Young,
    )
    .to_handle_checked();
    {
        rt::scoped!(
            TestExternalOneByteResource,
            one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize)
        );
        let ext_one_byte_string = Factory::new_external_string_from_one_byte(
            factory,
            &raw mut one_byte_resource as *mut ExternalOneByteStringResource,
        )
        .to_handle_checked();
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(isolate, ext_one_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, one_byte_stream.get(), length, start, end);
        // This avoids the GC from trying to free a stack allocated resource.
        if is_external_string_heap_object(ext_one_byte_string.deref().base) {
            ExternalString::release_resource_for_testing(
                cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(ext_one_byte_string)
                    .arrow()
                    .arrow(),
                isolate,
            );
        }
    }
    // 1-byte generic i::String
    {
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(isolate, one_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, string_stream.get(), length, start, end);
    }
    // 2-byte generic i::String
    {
        let two_byte_string =
            Factory::new_string_from_two_byte(factory, two_byte_vector, AllocationType::Young).to_handle_checked();
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(isolate, two_byte_string, start as i32, end as i32)));
        test_character_stream(one_byte_source, two_byte_string_stream.get(), length, start, end);
    }
    // Streaming has no notion of start/end, so let's skip streaming tests for
    // these cases.
    if start != 0 || end != length {
        return;
    }
    // 1-byte streaming stream, single + many chunks.
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(
            ChunkSource,
            single_chunk = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut single_chunk.base.base, StreamedSourceEncoding::ONE_BYTE)));
        test_character_stream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, true)
        );
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::reset_ptr::<(), (), ()>(
            &raw mut one_byte_streaming_stream,
            ScannerStream::for_external_source_stream_base(
                &raw mut many_chunks.base.base,
                StreamedSourceEncoding::ONE_BYTE,
            ),
        );
        test_character_stream(one_byte_source, one_byte_streaming_stream.get(), length, start, end);
    }
    // UTF-8 streaming stream, single + many chunks.
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(
            ChunkSource,
            chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, utf8_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunks.base.base, StreamedSourceEncoding::UTF8)));
        test_character_stream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 1, rt::ptr_diff(data_end, data) as usize, true)
        );
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::reset_ptr::<(), (), ()>(
            &raw mut utf8_streaming_stream,
            ScannerStream::for_external_source_stream_base(
                &raw mut many_chunks.base.base,
                StreamedSourceEncoding::UTF8,
            ),
        );
        test_character_stream(one_byte_source, utf8_streaming_stream.get(), length, start, end);
    }
    // 2-byte streaming stream, single + many chunks.
    {
        let data = two_byte_vector.begin() as *const u8;
        let data_end = two_byte_vector.end() as *const u8;
        rt::scoped!(
            ChunkSource,
            chunks = ChunkSource::with_data(data, 2, rt::ptr_diff(data_end, data) as usize, false)
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunks.base.base, StreamedSourceEncoding::TWO_BYTE)));
        test_character_stream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
        rt::scoped!(
            ChunkSource,
            many_chunks = ChunkSource::with_data(data, 2, rt::ptr_diff(data_end, data) as usize, true)
        );
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::reset_ptr::<(), (), ()>(
            &raw mut two_byte_streaming_stream,
            ScannerStream::for_external_source_stream_base(
                &raw mut many_chunks.base.base,
                StreamedSourceEncoding::TWO_BYTE,
            ),
        );
        test_character_stream(one_byte_source, two_byte_streaming_stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 1-byte chunks
    {
        let data = one_byte_vector.begin();
        let data_end = one_byte_vector.end();
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(
                data,
                0,
                rt::ptr_diff(data_end, data) as usize,
                ChunkEncoding::OneByte,
            ),
        );
        rt::scoped!(
            FlexibleChunkSource,
            single_chunk = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut single_chunk.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, many_chunks_vec = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        let mut chunk_size: usize = 1;
        let mut i: usize = 0;
        while i < length as usize {
            let len = chunk_size.min((length as usize).wrapping_sub(i));
            vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
                &raw mut many_chunks_vec,
                &mut FlexibleExternalSourceStreamChunk::new(data.add(i), i, len, ChunkEncoding::OneByte),
            );
            i = i.wrapping_add(chunk_size);
            chunk_size = chunk_size.wrapping_add(1);
        }
        rt::scoped!(
            FlexibleChunkSource,
            many_chunks = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const many_chunks_vec))
                .0
            )
        );
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::reset_ptr::<(), (), ()>(
            &raw mut stream,
            ScannerStream::for_external_source_stream_base(
                &raw mut many_chunks.base.base,
                StreamedSourceEncoding::FLEXIBLE_UTF16,
            ),
        );
        test_character_stream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: pure 2-byte chunks
    {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(
                two_byte_vector.begin() as *const u8,
                0,
                length as usize,
                ChunkEncoding::TwoByte,
            ),
        );
        rt::scoped!(
            FlexibleChunkSource,
            single_chunk = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut single_chunk.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
    }
    // Flexible UTF-16 streaming stream: alternating mixed chunks
    {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        let mut i: usize = 0;
        while i < length as usize {
            let chunk_len = (length as usize).wrapping_sub(i).min(2);
            let encoding: ChunkEncoding = if i % 4 == 0 { ChunkEncoding::OneByte } else { ChunkEncoding::TwoByte };
            let chunk_data: *const u8 = if matches!(encoding, ChunkEncoding::OneByte) {
                one_byte_vector.begin().add(i)
            } else {
                two_byte_vector.begin().add(i) as *const u8
            };
            vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
                &raw mut chunks,
                &mut FlexibleExternalSourceStreamChunk::new(chunk_data, i, chunk_len, encoding),
            );
            i = i.wrapping_add(chunk_len);
        }
        rt::scoped!(
            FlexibleChunkSource,
            mixed_chunks = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut mixed_chunks.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        test_character_stream(one_byte_source, stream.get(), length, start, end);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCharacterStreamsTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestCharacterStreamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handles = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        test_character_streams(c"abcdefghi".as_ptr(), 9, 0, 0);
        test_character_streams(b"abc\0\n\r\x7f\0".as_ptr() as *const i8, 7, 0, 0);
        test_character_streams(b"\0\0".as_ptr() as *const i8, 1, 0, 0);
        test_character_streams(rt::EMPTY.as_ptr(), 0, 0, 0);
        // 4k large buffer.
        rt::local!(buffer, [i8; 4097]);
        let mut i: u32 = 0;
        while (i as usize) < rt::len(buffer) {
            *(buffer as *mut i8).offset(i as isize) = (i & 0x7F) as i8;
            i += 1;
        }
        (*buffer)[rt::len(buffer) - 1] = 0;
        test_character_streams(buffer as *const i8, (rt::len(buffer) - 1) as u32, 0, 0);
        test_character_streams(buffer as *const i8, (rt::len(buffer) - 1) as u32, 576, 3298);
    }
}

pub static SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_character_streams_test_test_info() {
    *SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CharacterStreams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 728)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 728), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 728), UniquePtrScannerStreamsTestCharacterStreamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestCharacterStreamsTest>, UniquePtrScannerStreamsTestCharacterStreamsTest>(TestFactoryImpl::<ScannerStreamsTestCharacterStreamsTest>::new_scanner_streams_test_character_streams_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestCharacterStreamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCharacterStreamsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestCharacterStreamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_CHARACTER_STREAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestCharacterStreamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestCharacterStreamsTestVtable {
        destroy: ScannerStreamsTestCharacterStreamsTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestCharacterStreamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestCharacterStreamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for crbug.com/651333. Read invalid utf-8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress651333Test {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRegress651333Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Run the test for all sub-strings 0..N of bytes, to make sure we hit the
        // error condition in and at chunk boundaries.
        let mut len: usize = 0;
        while len < rt::len(TEST_BODY_BYTES.p()) {
            {
                // Read len bytes from bytes, and compare against the expected unicode
                // characters. Expect BAD_CHAR ( == Unicode replacement char == code point
                // 65533) instead of the incorrectly coded Latin1 char.
                rt::scoped!(
                    ChunkSource,
                    chunks = ChunkSource::with_data(TEST_BODY_BYTES.p() as *const u8, 1, len, false)
                );
                rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunks.base.base, StreamedSourceEncoding::UTF8)));
                for i in 0..len {
                    let _cmp = cmp_eq_impl_u16(
                        *(TEST_BODY_UNICODE.p() as *const u16).add(i),
                        Utf16CharacterStream::advance(stream.arrow()),
                    );
                    rt::check!(_cmp, v8_fatal, c"unicode[i] == stream->Advance()");
                }
                let _cmp =
                    cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
                rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            }
            len += 1;
        }
    }
}

pub static SCANNER_STREAMS_TEST_REGRESS651333_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_regress651333_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS651333_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress651333".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                749,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                749,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                749,
            ),
            UniquePtrScannerStreamsTestRegress651333Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestRegress651333Test>,
                    UniquePtrScannerStreamsTestRegress651333Test,
                >(
                    TestFactoryImpl::<ScannerStreamsTestRegress651333Test>::new_scanner_streams_test_regress651333_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

/// Anad, with n == n-with-tilde.
pub static TEST_BODY_BYTES: rt::Const<[u8; 5]> = rt::Const::new([65, 241, 97, 100, 0]);

pub static TEST_BODY_UNICODE: rt::Const<[u16; 4]> = rt::Const::new([65, 65533, 97, 100]);

impl ScannerStreamsTestRegress651333Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_REGRESS651333_TEST_VTABLE);
        // Regression test for crbug.com/651333. Read invalid utf-8.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress651333TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress651333Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress651333Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_REGRESS651333_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress651333TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRegress651333TestVtable {
        destroy: ScannerStreamsTestRegress651333Test::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRegress651333Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRegress651333Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_chunk_stream_against_reference(cases: *mut *const i8, unicode_expected: *const VectorU16Vector) {
    let mut c: usize = 0;
    while c < VectorU16Vector::size(unicode_expected) {
        {
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_str(*cases.add(c)));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            let mut i: usize = 0;
            while i < vector::<u16, allocator<u16>>::size(VectorU16Vector::index(unicode_expected, c)) {
                let _cmp = cmp_eq_impl_u16(
                    *vector::<u16, allocator<u16>>::index(VectorU16Vector::index(unicode_expected, c), i),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_expected[c][i] == stream->Advance()");
                i += 1;
            }
            let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
            Utf16CharacterStream::seek(stream.arrow(), 0);
            let mut i: usize = 0;
            while i < vector::<u16, allocator<u16>>::size(VectorU16Vector::index(unicode_expected, c)) {
                let _cmp = cmp_eq_impl_u16(
                    *vector::<u16, allocator<u16>>::index(VectorU16Vector::index(unicode_expected, c), i),
                    Utf16CharacterStream::advance(stream.arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"unicode_expected[c][i] == stream->Advance()");
                i += 1;
            }
            let _cmp = cmp_eq_impl_8(Utf16CharacterStream::END_OF_INPUT, Utf16CharacterStream::advance(stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"i::Utf16CharacterStream::kEndOfInput == stream->Advance()");
        }
        c += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6377Test {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRegress6377Test {
    pub unsafe fn test_body(this: *mut Self) {
        // first chunk - start of 4-byte seq
        // second chunk - end of 4-byte seq
        // first chunk - start of 3-byte seq
        // second chunk - one-byte end of 3-byte seq
        // first chunk - start of 2-byte seq
        // second chunk - end of 2-byte seq
        // first chunk - start of 4-byte seq
        // second chunk - one-byte end of 4-byte seq
        // and an 'a' + start of 2-byte seq
        let mut cases: [*const i8; 4] = [
            /* and an 'a' */ b"\xf0\x90\0\x80\x80a\0\0".as_ptr() as *const i8,
            /* and an 'a' */ b"\xe0\xbf\0\xbfa\0\0".as_ptr() as *const i8,
            /* and an 'a' */ b"\xc3\0\xbfa\0\0".as_ptr() as *const i8,
            /* third chunk - end of 2-byte seq */ b"\xf0\x90\x80\0\x80a\xc3\0\xbf\0\0".as_ptr() as *const i8,
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected =
                VectorU16Vector::from_initializer_list_u16(initializer_list::<vector<u16, allocator<u16>>>::of(
                    &rt::scoped([
                        vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[
                            0xD800, 0xDC00, 97
                        ])),
                        vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[0xFFF, 97])),
                        vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[0xFF, 97])),
                        vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[
                            0xD800, 0xDC00, 97, 0xFF
                        ]))
                    ])
                    .0
                ))
        );
        check_eq_3!(
            VectorU16Vector::size(&raw const unicode_expected),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(&raw mut cases as *mut *const i8, &raw const unicode_expected);
    }
}

pub static SCANNER_STREAMS_TEST_REGRESS6377_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_regress6377_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS6377_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress6377".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                790,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                790,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                790,
            ),
            UniquePtrScannerStreamsTestRegress6377Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestRegress6377Test>,
                    UniquePtrScannerStreamsTestRegress6377Test,
                >(
                    TestFactoryImpl::<ScannerStreamsTestRegress6377Test>::new_scanner_streams_test_regress6377_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTestRegress6377Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_REGRESS6377_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6377TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress6377Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress6377Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_REGRESS6377_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress6377TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRegress6377TestVtable {
        destroy: ScannerStreamsTestRegress6377Test::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRegress6377Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRegress6377Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6836Test {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRegress6836Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 0xC2 is a lead byte, but there's no continuation. The bug occurs when
        // this happens near the chunk end.
        // Last chunk ends with a 2-byte char lead.
        // Last chunk ends with a 3-byte char lead and only one continuation
        // character.
        let mut cases: [*const i8; 3] = [
            b"X\xc2Y\0\0".as_ptr() as *const i8,
            b"X\xc2\0\0".as_ptr() as *const i8,
            b"X\xe0\xbf\0\0".as_ptr() as *const i8,
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected = VectorU16Vector::from_initializer_list_u16(initializer_list::<
                vector<u16, allocator<u16>>,
            >::of(
                &rt::scoped([
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[
                        0x58, 0xFFFD, 0x59
                    ])),
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[0x58, 0xFFFD])),
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&[0x58, 0xFFFD]))
                ])
                .0
            ))
        );
        check_eq_3!(
            VectorU16Vector::size(&raw const unicode_expected),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(&raw mut cases as *mut *const i8, &raw const unicode_expected);
    }
}

pub static SCANNER_STREAMS_TEST_REGRESS6836_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_regress6836_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS6836_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress6836".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                819,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                819,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                819,
            ),
            UniquePtrScannerStreamsTestRegress6836Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestRegress6836Test>,
                    UniquePtrScannerStreamsTestRegress6836Test,
                >(
                    TestFactoryImpl::<ScannerStreamsTestRegress6836Test>::new_scanner_streams_test_regress6836_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTestRegress6836Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_REGRESS6836_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress6836TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress6836Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress6836Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_REGRESS6836_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress6836TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRegress6836TestVtable {
        destroy: ScannerStreamsTestRegress6836Test::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRegress6836Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRegress6836Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Overlong 2-byte sequence.
        // Another overlong 2-byte sequence.
        // Overlong 3-byte sequence.
        // Overlong 4-byte sequence.
        // Invalid 3-byte sequence (reserved for surrogates).
        // Invalid 4-bytes sequence (value out of range).
        let mut cases: [*const i8; 6] = [
            b"X\xc0\xbfY\0\0".as_ptr() as *const i8,
            b"X\xc1\xbfY\0\0".as_ptr() as *const i8,
            b"X\xe0\x9f\xbfY\0\0".as_ptr() as *const i8,
            b"X\xf0\x89\xbf\xbfY\0\0".as_ptr() as *const i8,
            b"X\xed\xa0\x80Y\0\0".as_ptr() as *const i8,
            b"X\xf4\x90\x80\x80Y\0\0".as_ptr() as *const i8,
        ];
        rt::scoped!(
            VectorU16Vector,
            unicode_expected = {
                rt::temp!(t, [vector<u16, allocator<u16>>; 6]);
                let a = t.p() as *mut vector<u16, allocator<u16>>;
                let t_2: [u16; 4] = [0x58, 0xFFFD, 0xFFFD, 0x59];
                *a = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_2));
                let t_3: [u16; 4] = [0x58, 0xFFFD, 0xFFFD, 0x59];
                *a.add(1) =
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_3));
                let t_4: [u16; 5] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(2) =
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_4));
                let t_5: [u16; 6] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(3) =
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_5));
                let t_6: [u16; 5] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(4) =
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_6));
                let t_7: [u16; 6] = [0x58, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x59];
                *a.add(5) =
                    vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::<u16>::of(&raw const t_7));
                VectorU16Vector::from_initializer_list_u16(initializer_list::<vector<u16, allocator<u16>>>::of(
                    t.live(),
                ))
            }
        );
        check_eq_3!(
            VectorU16Vector::size(&raw const unicode_expected),
            arraysize!(cases),
            c"unicode_expected.size() == (sizeof(ArraySizeHelper(cases)))"
        );
        test_chunk_stream_against_reference(&raw mut cases as *mut *const i8, &raw const unicode_expected);
    }
}

pub static SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_test_overlong_and_invalid_sequences_test_test_info() {
    *SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestOverlongAndInvalidSequences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                839,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                839,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                839,
            ),
            UniquePtrScannerStreamsTestTestOverlongAndInvalidSequencesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestTestOverlongAndInvalidSequencesTest>,
                    UniquePtrScannerStreamsTestTestOverlongAndInvalidSequencesTest,
                >(TestFactoryImpl::<
                    ScannerStreamsTestTestOverlongAndInvalidSequencesTest,
                >::new_scanner_streams_test_test_overlong_and_invalid_sequences_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTestTestOverlongAndInvalidSequencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestTestOverlongAndInvalidSequencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_TEST_OVERLONG_AND_INVALID_SEQUENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestTestOverlongAndInvalidSequencesTestVtable {
        destroy: ScannerStreamsTestTestOverlongAndInvalidSequencesTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestTestOverlongAndInvalidSequencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestTestOverlongAndInvalidSequencesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingCharacterStreamTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRelocatingCharacterStreamTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, true);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
        );
        let string: *const i8 = c"abcd".as_ptr();
        let length = rt::strlen(string) as i32;
        rt::scoped!(Global<v8_primitive::String>, two_byte_string_global = Global::<v8_primitive::String>::new());
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, uc16_buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
            for i in 0..length {
                *uc16_buffer.index(i as usize) = *string.offset(i as isize) as u16;
            }
            let two_byte_vector = ConstVector::<u16>::with_data(uc16_buffer.get(), length as usize);
            let two_byte_string = Factory::new_string_from_two_byte(
                isolate::Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                two_byte_vector,
                AllocationType::Young,
            )
            .to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), two_byte_string, 0, length)));
            let _cmp = cmp_eq_impl_i8_2(b'a' as i8, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"'a' == two_byte_string_stream->Advance()");
            let _cmp = cmp_eq_impl_i8_2(b'b' as i8, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"'b' == two_byte_string_stream->Advance()");
            check_eq_3!(
                2,
                Utf16CharacterStream::pos(two_byte_string_stream.arrow()),
                c"size_t{2} == two_byte_string_stream->pos()"
            );
            PersistentBase::<v8_primitive::String>::reset_with_isolate(
                &raw mut two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &Utils::to_local::<String, v8_primitive::String>(two_byte_string),
            );
            HeapObject::address(two_byte_string.arrow().arrow() as *const HeapObject)
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate)
            ))
        );
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<isolate::Isolate>());
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&PersistentBase::<
                v8_primitive::String,
            >::get(
                &raw const two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            )));
            BasePage::set_forced_evacuation_candidate_for_testing(
                MutablePage::from_heap_object(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    two_byte_string.deref().base,
                ) as *mut BasePage,
                true,
            );
        }
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<isolate::Isolate>());
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&PersistentBase::<
                v8_primitive::String,
            >::get(
                &raw const two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            )));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), two_byte_string, 2, length)));
            // GC moved the string.
            let _cmp = cmp_ne_impl_usize(raw_string_address, two_byte_string.base.address());
            rt::check!(_cmp, v8_fatal, c"raw_string_address != two_byte_string.address()");
            let _cmp = cmp_eq_impl_i8_2(b'c' as i8, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"'c' == two_byte_string_stream->Advance()");
            let _cmp = cmp_eq_impl_i8_2(b'd' as i8, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"'d' == two_byte_string_stream->Advance()");
        }
    }
}

pub static SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_relocating_character_stream_test_test_info() {
    *SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RelocatingCharacterStream".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 866)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 866), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 866), UniquePtrScannerStreamsTestRelocatingCharacterStreamTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestRelocatingCharacterStreamTest>, UniquePtrScannerStreamsTestRelocatingCharacterStreamTest>(TestFactoryImpl::<ScannerStreamsTestRelocatingCharacterStreamTest>::new_scanner_streams_test_relocating_character_stream_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestRelocatingCharacterStreamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingCharacterStreamTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestRelocatingCharacterStreamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_RELOCATING_CHARACTER_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRelocatingCharacterStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRelocatingCharacterStreamTestVtable {
        destroy: ScannerStreamsTestRelocatingCharacterStreamTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRelocatingCharacterStreamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRelocatingCharacterStreamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test relies on the invariant that GC will move objects.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, true);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
        );
        let string: *const u16 = (const { &rt::utf16::<5>("abc☃") }).as_ptr();
        let length = CharTraitsU16::length(string) as i32;
        rt::scoped!(Global<v8_primitive::String>, two_byte_string_global = Global::<v8_primitive::String>::new());
        let raw_string_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, uc16_buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
            for i in 0..length {
                *uc16_buffer.index(i as usize) = *string.offset(i as isize);
            }
            let two_byte_vector = ConstVector::<u16>::with_data(uc16_buffer.get(), length as usize);
            let two_byte_string = Factory::new_string_from_two_byte(
                isolate::Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                two_byte_vector,
                AllocationType::Young,
            )
            .to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), two_byte_string, 0, length)));
            // Seek to offset 2 so that the buffer_pos is not zero initially.
            Utf16CharacterStream::seek(two_byte_string_stream.arrow(), 2);
            let _cmp = cmp_eq_impl_i8_2(b'c' as i8, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"'c' == two_byte_string_stream->Advance()");
            check_eq_3!(
                3,
                Utf16CharacterStream::pos(two_byte_string_stream.arrow()),
                c"size_t{3} == two_byte_string_stream->pos()"
            );
            PersistentBase::<v8_primitive::String>::reset_with_isolate(
                &raw mut two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &Utils::to_local::<String, v8_primitive::String>(two_byte_string),
            );
            HeapObject::address(two_byte_string.arrow().arrow() as *const HeapObject)
        };
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate)
            ))
        );
        // 1st GC moves `two_byte_string` to old space and 2nd GC evacuates it within
        // old space.
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<isolate::Isolate>());
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&PersistentBase::<
                v8_primitive::String,
            >::get(
                &raw const two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            )));
            BasePage::set_forced_evacuation_candidate_for_testing(
                MutablePage::from_heap_object(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    two_byte_string.deref().base,
                ) as *mut BasePage,
                true,
            );
        }
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<isolate::Isolate>());
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let two_byte_string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&PersistentBase::<
                v8_primitive::String,
            >::get(
                &raw const two_byte_string_global.base,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            )));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), two_byte_string, 3, length)));
            // GC moved the string and buffer was updated to the correct location.
            let _cmp = cmp_ne_impl_usize(raw_string_address, two_byte_string.base.address());
            rt::check!(_cmp, v8_fatal, c"raw_string_address != two_byte_string.address()");
            // Check that we correctly moved based on buffer_pos, not based on a
            // position of zero.
            let _cmp = cmp_eq_impl_u16(9731, Utf16CharacterStream::advance(two_byte_string_stream.arrow()));
            rt::check!(_cmp, v8_fatal, c"u'\\u2603' == two_byte_string_stream->Advance()");
            check_eq_3!(
                4,
                Utf16CharacterStream::pos(two_byte_string_stream.arrow()),
                c"size_t{4} == two_byte_string_stream->pos()"
            );
        }
    }
}

pub static SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_relocating_unbuffered_character_stream_test_test_info() {
    *SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RelocatingUnbufferedCharacterStream".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 926)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 926), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 926), UniquePtrScannerStreamsTestRelocatingUnbufferedCharacterStreamTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest>, UniquePtrScannerStreamsTestRelocatingUnbufferedCharacterStreamTest>(TestFactoryImpl::<ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest>::new_scanner_streams_test_relocating_unbuffered_character_stream_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_RELOCATING_UNBUFFERED_CHARACTER_STREAM_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRelocatingUnbufferedCharacterStreamTestVtable {
        destroy: ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRelocatingUnbufferedCharacterStreamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCloneCharacterStreamsTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestCloneCharacterStreamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handles = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let factory = isolate::Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let one_byte_source: *const i8 = c"abcdefghi".as_ptr();
        let length = rt::strlen(one_byte_source) as u32;
        // Check that cloning a character stream does not update

        // 2-byte external string
        rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, uc16_buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
        let two_byte_vector = ConstVector::<u16>::with_data(uc16_buffer.get(), length as i32 as usize);
        {
            for i in 0..length {
                *uc16_buffer.index(i as usize) = *one_byte_source.offset(i as isize) as u16;
            }
            rt::scoped!(TestExternalResource, resource = TestExternalResource::new(uc16_buffer.get(), length as i32));
            let uc16_string = new_external_two_byte_string_from_resource(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                &raw mut resource,
            );
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, uc16_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), uc16_string, 0, length as i32)));
            check!(LockChecker::is_locked(&raw const resource.base_lock_checker), c"resource.IsLocked()");
            check_eq!(1, LockChecker::lock_depth(&raw const resource.base_lock_checker), c"1 == resource.LockDepth()");
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, cloned = Utf16CharacterStream::clone(uc16_stream.arrow()));
            check_eq!(2, LockChecker::lock_depth(&raw const resource.base_lock_checker), c"2 == resource.LockDepth()");
            unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::assign_move::<(), (), ()>(
                &raw mut uc16_stream,
                &raw mut cloned,
            );
            check_eq!(1, LockChecker::lock_depth(&raw const resource.base_lock_checker), c"1 == resource.LockDepth()");
            test_clone_character_stream(one_byte_source, uc16_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if is_external_string_heap_object(uc16_string.deref().base) {
                ExternalString::release_resource_for_testing(
                    cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(uc16_string).arrow().arrow(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
            }
        }
        // 1-byte external string
        let one_byte_vector = one_byte_vector_with_length(one_byte_source, length as i32 as usize);
        let one_byte_string = FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            one_byte_vector,
            AllocationType::Young,
        )
        .to_handle_checked();
        {
            rt::scoped!(
                TestExternalOneByteResource,
                one_byte_resource = TestExternalOneByteResource::new(one_byte_source, length as usize)
            );
            let ext_one_byte_string = Factory::new_external_string_from_one_byte(
                factory,
                &raw mut one_byte_resource as *mut ExternalOneByteStringResource,
            )
            .to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), ext_one_byte_string, 0, length as i32)));
            test_clone_character_stream(one_byte_source, one_byte_stream.get(), length);
            // This avoids the GC from trying to free a stack allocated resource.
            if is_external_string_heap_object(ext_one_byte_string.deref().base) {
                ExternalString::release_resource_for_testing(
                    cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(ext_one_byte_string)
                        .arrow()
                        .arrow(),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                );
            }
        }
        // Relocatable streams are't clonable.
        {
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), one_byte_string, 0, length as i32)));
            check!(!Utf16CharacterStream::can_be_cloned(string_stream.arrow()), c"!string_stream->can_be_cloned()");
            let two_byte_string =
                Factory::new_string_from_two_byte(factory, two_byte_vector, AllocationType::Young).to_handle_checked();
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_string_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(TestWithIsolate::i_isolate(this as *const TestWithIsolate), two_byte_string, 0, length as i32)));
            check!(
                !Utf16CharacterStream::can_be_cloned(two_byte_string_stream.arrow()),
                c"!two_byte_string_stream->can_be_cloned()"
            );
        }
        // Chunk sources are cloneable.
        {
            let mut chunks: [*const i8; 3] = [c"1234".as_ptr(), c"5678".as_ptr(), rt::EMPTY.as_ptr()];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, one_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::ONE_BYTE)));
            test_clone_character_stream(c"12345678".as_ptr(), one_byte_streaming_stream.get(), 8);
        }
        {
            let mut chunks: [*const i8; 3] = [c"1234".as_ptr(), c"5678".as_ptr(), rt::EMPTY.as_ptr()];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_i8(&raw mut chunks as *mut *const i8));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, utf8_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
            check!(
                Utf16CharacterStream::can_be_cloned(utf8_streaming_stream.arrow()),
                c"utf8_streaming_stream->can_be_cloned()"
            );
            test_clone_character_stream(c"12345678".as_ptr(), utf8_streaming_stream.get(), 8);
        }
        {
            let mut chunks: [*const u16; 3] = [
                (const { &rt::utf16::<5>("1234") }).as_ptr(),
                (const { &rt::utf16::<5>("5678") }).as_ptr(),
                (const { &rt::utf16::<1>("") }).as_ptr(),
            ];
            rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_u16(&raw mut chunks as *mut *const u16));
            rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, two_byte_streaming_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::TWO_BYTE)));
            check!(
                Utf16CharacterStream::can_be_cloned(two_byte_streaming_stream.arrow()),
                c"two_byte_streaming_stream->can_be_cloned()"
            );
            test_clone_character_stream(c"12345678".as_ptr(), two_byte_streaming_stream.get(), 8);
        }
    }
}

pub static SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_clone_character_streams_test_test_info() {
    *SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CloneCharacterStreams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 992)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 992), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 992), UniquePtrScannerStreamsTestCloneCharacterStreamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestCloneCharacterStreamsTest>, UniquePtrScannerStreamsTestCloneCharacterStreamsTest>(TestFactoryImpl::<ScannerStreamsTestCloneCharacterStreamsTest>::new_scanner_streams_test_clone_character_streams_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestCloneCharacterStreamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestCloneCharacterStreamsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestCloneCharacterStreamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_CLONE_CHARACTER_STREAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestCloneCharacterStreamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestCloneCharacterStreamsTestVtable {
        destroy: ScannerStreamsTestCloneCharacterStreamsTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestCloneCharacterStreamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestCloneCharacterStreamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSource {
    pub base: ExternalSourceStream,
    pub returned: bool,
}

impl OverlongMockSource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalSourceStream::destroy(this as *mut ExternalSourceStream); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), returned: false };
        this.base.base.vptr = rt::table!(OVERLONG_MOCK_SOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        if (*this).returned {
            return 0;
        }
        let size = v8_primitive::String::MAX_LENGTH as usize + 100;
        let buffer = rt::operator_new_array(rt::array_size::<u8>(size, 0)) as *mut u8;
        rt::memset(buffer as *mut rt::c_void, b'a' as i32, size);
        *buffer.add(size - 2) = 0xC4;
        *buffer.add(size - 1) = 0x80;
        *src = buffer;
        (*this).returned = true;
        size
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverlongMockSourceVtable {
    pub destroy: unsafe fn(*mut OverlongMockSource),
    pub delete: unsafe fn(*mut OverlongMockSource),
    pub get_more_data: unsafe fn(*mut OverlongMockSource, *mut *const u8) -> usize,
}

pub static OVERLONG_MOCK_SOURCE_VTABLE: rt::Const<(rt::VTable<OverlongMockSourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OverlongMockSourceVtable {
            destroy: OverlongMockSource::destroy,
            delete: |p0| unsafe {
                OverlongMockSource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_more_data: OverlongMockSource::get_more_data,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut source = OverlongMockSource::new();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ std::unique_ptr<v8::internal::Utf16CharacterStream> stream( v8::internal::ScannerStream::For( &source, v8::ScriptCompiler::StreamedSource::UTF8)); stream->Advance(); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1124, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                {
                                    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut source.base.base, StreamedSourceEncoding::UTF8)));
                                    Utf16CharacterStream::advance(stream.arrow());
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                        1124,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_stream_size_exceeds_max_bounds_test_test_info() {
    *SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StreamSizeExceedsMaxBounds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1115)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1115), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1115), UniquePtrScannerStreamsTestStreamSizeExceedsMaxBoundsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestStreamSizeExceedsMaxBoundsTest>, UniquePtrScannerStreamsTestStreamSizeExceedsMaxBoundsTest>(TestFactoryImpl::<ScannerStreamsTestStreamSizeExceedsMaxBoundsTest>::new_scanner_streams_test_stream_size_exceeds_max_bounds_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestStreamSizeExceedsMaxBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestStreamSizeExceedsMaxBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_STREAM_SIZE_EXCEEDS_MAX_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestStreamSizeExceedsMaxBoundsTestVtable {
        destroy: ScannerStreamsTestStreamSizeExceedsMaxBoundsTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestStreamSizeExceedsMaxBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestStreamSizeExceedsMaxBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress523440299Test {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestRegress523440299Test {
    pub unsafe fn test_body(this: *mut Self) {
        let chunk_size: usize = 4096;
        rt::scoped!(vector<u8, allocator<u8>>, c0 = vector::<u8, allocator<u8>>::new());
        vector::<u8, allocator<u8>>::reserve_4(&raw mut c0, chunk_size);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c0, b'/');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c0, b'*');
        for _ in 0..chunk_size - 3 {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c0, b'a');
        }
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c0, 0xE0);
        check_eq_3!(vector::<u8, allocator<u8>>::size(&raw const c0), chunk_size, c"c0.size() == kChunkSize");
        rt::scoped!(vector<u8, allocator<u8>>, c1 = vector::<u8, allocator<u8>>::new());
        vector::<u8, allocator<u8>>::reserve_4(&raw mut c1, chunk_size);
        rt::scoped!(
            string,
            head = string::with_s(c"*/\nfunction f(arguments){\"use strict\";".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        for c in rt::values(string::begin_mut(&raw mut head).__i, string::end_mut(&raw mut head).__i) {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c1, c as u8);
        }
        let m: usize = 50;
        while vector::<u8, allocator<u8>>::size(&raw const c1) < m {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c1, b' ');
        }
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c1, 0xC2);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c1, 0xA0);
        while vector::<u8, allocator<u8>>::size(&raw const c1) < chunk_size {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c1, b' ');
        }
        check_eq_3!(vector::<u8, allocator<u8>>::size(&raw const c1), chunk_size, c"c1.size() == kChunkSize");
        rt::scoped!(vector<u8, allocator<u8>>, c2 = vector::<u8, allocator<u8>>::new());
        for _ in 0..200usize {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c2, b' ');
        }
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c2, b'}');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut c2, b'\n');
        rt::scoped!(
            VectorU8Vector,
            chunks = VectorU8Vector::from_initializer_list_u8(initializer_list::<vector<u8, allocator<u8>>>::of(
                &rt::scoped([
                    vector::<u8, allocator<u8>>::new_copy_vector(&raw const c0),
                    vector::<u8, allocator<u8>>::new_copy_vector(&raw const c1),
                    vector::<u8, allocator<u8>>::new_copy_vector(&raw const c2)
                ])
                .0
            ))
        );
        rt::scoped!(ChunkSource, chunk_source = ChunkSource::from_u8(&raw const chunks));
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut chunk_source.base.base, StreamedSourceEncoding::UTF8)));
        // Advance into chunk 2 to force chunk 1 and chunk 2 to be fetched and
        // processed. We advance 8200 times (which is into chunk 2, since chunk 0
        // and chunk 1 together only have 4095 + 4095 = 8190 chars).
        for _ in 0..8200usize {
            Utf16CharacterStream::advance(stream.arrow());
        }
        // Now seek backwards to position 4109 (the '(' character in head).
        // Because chunk 1 is already in the chunks list, search_position will try to
        // optimize the seek.
        // Without the fix, search_position treats chunk 1 as ASCII-only and
        // incorrectly sets the decoder state to ACCEPT mid-character, leading to a
        // parser desync. With the fix, it correctly realizes chunk 1 did not start in
        // ACCEPT, and falls back to the exact skip_to_position logic.
        Utf16CharacterStream::seek(stream.arrow(), 4109);
        // Character 4109 should be '(' (0x28).
        // Without the fix, the seek desyncs and skips '(' so it reads 'a' (0x61)
        // instead.
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'(' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == '('");
    }
}

pub static SCANNER_STREAMS_TEST_REGRESS523440299_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_regress523440299_test_test_info() {
    *SCANNER_STREAMS_TEST_REGRESS523440299_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regress523440299".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1127)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1127), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1127), UniquePtrScannerStreamsTestRegress523440299Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestRegress523440299Test>, UniquePtrScannerStreamsTestRegress523440299Test>(TestFactoryImpl::<ScannerStreamsTestRegress523440299Test>::new_scanner_streams_test_regress523440299_test())).0) as *mut TestFactoryBase)
    };
}

impl ScannerStreamsTestRegress523440299Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_REGRESS523440299_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestRegress523440299TestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub delete: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub set_up: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub test_body: unsafe fn(*mut ScannerStreamsTestRegress523440299Test),
    pub setup: unsafe fn(*mut ScannerStreamsTestRegress523440299Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_REGRESS523440299_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestRegress523440299TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestRegress523440299TestVtable {
        destroy: ScannerStreamsTestRegress523440299Test::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestRegress523440299Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestRegress523440299Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let large_size: usize = 1025;
        rt::scoped!(UniquePtrArray_2<[u8; 0], *mut u8>, large_data = UniquePtrArray_2::<[u8; 0], *mut u8>::with_ptr(rt::operator_new_array(large_size * size_of::<u8>()) as *mut u8));
        for i in 0..large_size {
            *large_data.index(i) = ((i % 26) as u8).wrapping_add(b'a');
        }
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(large_data.get(), 0, large_size, ChunkEncoding::OneByte),
        );
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut source.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        for i in 0..large_size {
            check_eq_3!(Utf16CharacterStream::pos(stream.arrow()), i, c"stream->pos() == i");
            let _cmp =
                cmp_eq_impl_u16_u32(Utf16CharacterStream::advance(stream.arrow()), (i % 26 + b'a' as usize) as u16);
            rt::check!(_cmp, v8_fatal, c"stream->Advance() == static_cast<uint16_t>((i % 26) + 'a')");
        }
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_flexible_stream_local_buffer_overflow_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FlexibleStreamLocalBufferOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1183,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1183,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(),
                1183,
            ),
            UniquePtrScannerStreamsTestFlexibleStreamLocalBufferOverflowTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest>,
                    UniquePtrScannerStreamsTestFlexibleStreamLocalBufferOverflowTest,
                >(TestFactoryImpl::<
                    ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest,
                >::new_scanner_streams_test_flexible_stream_local_buffer_overflow_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_LOCAL_BUFFER_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamLocalBufferOverflowTestVtable {
        destroy: ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestFlexibleStreamLocalBufferOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(TEST_BODY_C1.p() as *const u8, 0, 3, ChunkEncoding::OneByte),
        );
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(TEST_BODY_C2.p() as *const u8, 3, 3, ChunkEncoding::TwoByte),
        );
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(TEST_BODY_C3.p() as *const u8, 6, 3, ChunkEncoding::OneByte),
        );
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut source.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone = Utf16CharacterStream::clone(stream.arrow()));
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone.arrow()), 2);
        rt::check!(_cmp, v8_fatal, c"clone->pos() == 2");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone.arrow()), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"clone->Advance() == 'c'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'd'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'e' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'e'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'f' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'f'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'g' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'g'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'h' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'h'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'i' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'i'");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, clone2 = Utf16CharacterStream::clone(stream.arrow()));
        Utf16CharacterStream::seek(clone2.arrow(), 0);
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone2.arrow()), 0);
        rt::check!(_cmp, v8_fatal, c"clone2->pos() == 0");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'a'");
        Utf16CharacterStream::seek(clone2.arrow(), 4);
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone2.arrow()), 4);
        rt::check!(_cmp, v8_fatal, c"clone2->pos() == 4");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'e' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'e'");
        Utf16CharacterStream::seek(clone2.arrow(), 1);
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone2.arrow()), 1);
        rt::check!(_cmp, v8_fatal, c"clone2->pos() == 1");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'b'");
        Utf16CharacterStream::seek(clone2.arrow(), 3);
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'd'");
        Utf16CharacterStream::back(clone2.arrow());
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone2.arrow()), 3);
        rt::check!(_cmp, v8_fatal, c"clone2->pos() == 3");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'd' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'd'");
        Utf16CharacterStream::back(clone2.arrow());
        Utf16CharacterStream::back(clone2.arrow());
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(clone2.arrow()), 2);
        rt::check!(_cmp, v8_fatal, c"clone2->pos() == 2");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(clone2.arrow()), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == 'c'");
        Utf16CharacterStream::seek(clone2.arrow(), 9);
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(clone2.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"clone2->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Utf16CharacterStream::pos(stream.arrow()), 10);
        rt::check!(_cmp, v8_fatal, c"stream->pos() == 10");
    }
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_flexible_stream_clone_and_seek_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlexibleStreamCloneAndSeek".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1206)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1206), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1206), UniquePtrScannerStreamsTestFlexibleStreamCloneAndSeekTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestFlexibleStreamCloneAndSeekTest>, UniquePtrScannerStreamsTestFlexibleStreamCloneAndSeekTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamCloneAndSeekTest>::new_scanner_streams_test_flexible_stream_clone_and_seek_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_C1: rt::Const<[u8; 3]> = rt::Const::new([b'a', b'b', b'c']);

pub static TEST_BODY_C2: rt::Const<[u16; 3]> = rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

pub static TEST_BODY_C3: rt::Const<[u8; 3]> = rt::Const::new([b'g', b'h', b'i']);

impl ScannerStreamsTestFlexibleStreamCloneAndSeekTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestFlexibleStreamCloneAndSeekTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_CLONE_AND_SEEK_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamCloneAndSeekTestVtable {
        destroy: ScannerStreamsTestFlexibleStreamCloneAndSeekTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestFlexibleStreamCloneAndSeekTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestFlexibleStreamCloneAndSeekTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(
                SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C1.p() as *const u8,
                0,
                3,
                ChunkEncoding::OneByte,
            ),
        );
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(std::ptr::null::<u8>(), 3, 0, ChunkEncoding::TwoByte),
        );
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(
                SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C3.p() as *const u8,
                3,
                3,
                ChunkEncoding::TwoByte,
            ),
        );
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut source.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
    }
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_flexible_stream_empty_chunk_terminates_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlexibleStreamEmptyChunkTerminates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1273)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1273), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1273), UniquePtrScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest>, UniquePtrScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest>::new_scanner_streams_test_flexible_stream_empty_chunk_terminates_test())).0) as *mut TestFactoryBase)
    };
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_TEST_BODY_C3: rt::Const<[u16; 3]> =
    rt::Const::new([b'd' as u16, b'e' as u16, b'f' as u16]);

impl ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest),
    pub setup:
        unsafe fn(*mut ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_EMPTY_CHUNK_TERMINATES_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTestVtable {
        destroy: ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestFlexibleStreamEmptyChunkTerminatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamPastEndTest {
    pub base: TestWithIsolate,
}

impl ScannerStreamsTestFlexibleStreamPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>, chunks = vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::new());
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::push_back_move_4(
            &raw mut chunks,
            &mut FlexibleExternalSourceStreamChunk::new(
                SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_BODY_C1.p() as *const u8,
                0,
                3,
                ChunkEncoding::OneByte,
            ),
        );
        rt::scoped!(
            FlexibleChunkSource,
            source = FlexibleChunkSource::new(
                &mut rt::scoped(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::new_copy_vector_3::<28>(&raw const chunks))
                .0
            )
        );
        rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_external_source_stream_base(&raw mut source.base.base, StreamedSourceEncoding::FLEXIBLE_UTF16)));
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'a' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'a'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'b'");
        let _cmp = cmp_eq_impl_13::<u32, i8>(Utf16CharacterStream::advance(stream.arrow()), b'c' as i8);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == 'c'");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        // Advancing again past the end should return END_OF_INPUT and not
        // crash/assert.
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = cmp_eq_impl_usize(Utf16CharacterStream::pos(stream.arrow()), 5);
        rt::check!(_cmp, v8_fatal, c"stream->pos() == 5u");
        // Seeking past the end should not crash/assert.
        Utf16CharacterStream::seek(stream.arrow(), 10);
        let _cmp = cmp_eq_impl_usize(Utf16CharacterStream::pos(stream.arrow()), 10);
        rt::check!(_cmp, v8_fatal, c"stream->pos() == 10u");
        let _cmp = cmp_eq_impl_8(Utf16CharacterStream::advance(stream.arrow()), Utf16CharacterStream::END_OF_INPUT);
        rt::check!(_cmp, v8_fatal, c"stream->Advance() == i::Utf16CharacterStream::kEndOfInput");
        let _cmp = cmp_eq_impl_usize(Utf16CharacterStream::pos(stream.arrow()), 11);
        rt::check!(_cmp, v8_fatal, c"stream->pos() == 11u");
    }
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_streams_test_flexible_stream_past_end_test_test_info() {
    *SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ScannerStreamsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlexibleStreamPastEnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1298)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1298), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-streams-unittest.cc".as_ptr(), 1298), UniquePtrScannerStreamsTestFlexibleStreamPastEndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ScannerStreamsTestFlexibleStreamPastEndTest>, UniquePtrScannerStreamsTestFlexibleStreamPastEndTest>(TestFactoryImpl::<ScannerStreamsTestFlexibleStreamPastEndTest>::new_scanner_streams_test_flexible_stream_past_end_test())).0) as *mut TestFactoryBase)
    };
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_TEST_BODY_C1: rt::Const<[u8; 3]> =
    rt::Const::new([b'a', b'b', b'c']);

impl ScannerStreamsTestFlexibleStreamPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStreamsTestFlexibleStreamPastEndTestVtable {
    pub destroy: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub delete: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub set_up: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub tear_down: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub test_body: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest),
    pub setup: unsafe fn(*mut ScannerStreamsTestFlexibleStreamPastEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_STREAMS_TEST_FLEXIBLE_STREAM_PAST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerStreamsTestFlexibleStreamPastEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerStreamsTestFlexibleStreamPastEndTestVtable {
        destroy: ScannerStreamsTestFlexibleStreamPastEndTest::destroy,
        delete: |p0| unsafe {
            ScannerStreamsTestFlexibleStreamPastEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerStreamsTestFlexibleStreamPastEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
