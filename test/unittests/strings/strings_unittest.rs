// Copyright 2012 the V8 project authors. All rights reserved.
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
// From test/unittests/strings/strings-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_primitive;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, UseCounterFeature};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, Integer, NewStringType,
    SharedMemoryUsageRecorder, Utf8Value, WriteFlags,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrStringsTestArrayIndexHashRoundTripTest, UniquePtrStringsTestCachedHashOverflowTest,
    UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTest,
    UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest,
    UniquePtrStringsTestConsStringWithEmptyFirstFlattenTest, UniquePtrStringsTestCountBreakIteratorTest,
    UniquePtrStringsTestDeepOneByteTest, UniquePtrStringsTestExternalShortStringAddTest,
    UniquePtrStringsTestExternalStringIndexOfTest, UniquePtrStringsTestExternalizeDuringJsonStringifyTest,
    UniquePtrStringsTestFormatMessageTest, UniquePtrStringsTestHashArrayIndexStringsTest,
    UniquePtrStringsTestInternalizeExternalStringTest,
    UniquePtrStringsTestInternalizeExternalStringTwoByteOneByteContentTest,
    UniquePtrStringsTestInternalizeExternalStringTwoByteTest,
    UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTest,
    UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest,
    UniquePtrStringsTestInternalizeExternalTest, UniquePtrStringsTestInvalidExternalStringTest,
    UniquePtrStringsTestIsAsciiTest, UniquePtrStringsTestJSONStringifyWellFormedTest, UniquePtrStringsTestLineEndsTest,
    UniquePtrStringsTestRegress1402187Test, UniquePtrStringsTestRegress609831Test,
    UniquePtrStringsTestReplaceInvalidUtf8Test, UniquePtrStringsTestSliceFromConsTest,
    UniquePtrStringsTestSliceFromExternalTest, UniquePtrStringsTestSliceFromSliceTest,
    UniquePtrStringsTestStringCharacterStreamEdgeCasesTest, UniquePtrStringsTestStringCharacterStreamRandomTest,
    UniquePtrStringsTestStringEqualsTest, UniquePtrStringsTestStringOOMNewStringFromOneByteTest,
    UniquePtrStringsTestStringOOMNewStringFromUtf8Test, UniquePtrStringsTestStringReplaceAtomTwoByteResultTest,
    UniquePtrStringsTestTraverseTest, UniquePtrStringsTestTrivialSliceTest, UniquePtrStringsTestUtf8ConversionPerfTest,
    UniquePtrStringsTestUtf8ConversionTest,
    UniquePtrStringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
    UniquePtrStringsUninitializedTestOneByteArrayJoinTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_ge, check_not_null, cmp_eq_impl_tagged_tagged,
    cmp_gt_impl, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, arraysize_2};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    Vector, one_byte_vector_with_length, vector_of, vector_of_initializer_list, vector_of_with_size,
};
use crate::src::common::globals::{AllocationType, MAX_INT, NOT_FOUND};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_ne_impl_u32;
use crate::src::execution::isolate;
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::heap::AlwaysAllocateScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    is_cons_string, is_external_string_heap_object, is_internalized_string_heap_object, is_seq_one_byte_string,
    is_seq_string_heap_object, is_seq_two_byte_string, is_sliced_string_heap_object,
};
use crate::src::objects::name::{HashFieldType, Name};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ConsStringIterator, ExternalOneByteString, ExternalString, ExternalTwoByteString, SlicedString, String,
    StringCharacterStream, StringShape,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::allocation::{delete_array, new_array, str_dup};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i8;
use crate::test_::unittests::copies::lib::math::log10;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_platform_with_default_platform_mixin,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    CountersMode, StaticOneByteResource, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
    ascii_to_two_byte_string, ascii_to_two_byte_string_u16, try_run_js,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Adapted from http://en.wikipedia.org/wiki/Multiply-with-carry
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyRandomNumberGenerator {
    pub q: [u32; MyRandomNumberGenerator::Q_SIZE as usize],
    pub c: u32,
    pub i: u32,
}

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn construct(&self) { self.init(0x5688C73E); }

    #[inline]
    pub unsafe fn init(&self, seed: u32) {
        self.m().c = 362436;
        self.m().i = Self::Q_SIZE - 1;
        self.m().q[0] = seed;
        self.m().q[1] = seed.wrapping_add(INIT_PHI);
        self.m().q[2] = seed.wrapping_add(INIT_PHI).wrapping_add(INIT_PHI);
        for j in 3..Self::Q_SIZE {
            *self.q.p().cast::<u32>().offset(j as isize).m() = *self.q.p().cast::<u32>().offset((j - 3) as isize)
                ^ *self.q.p().cast::<u32>().offset((j - 2) as isize)
                ^ INIT_PHI
                ^ j;
        }
    }
}

pub const INIT_PHI: u32 = 0x9E3779B9;

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn next(&self) -> u32 {
        let a: usize = 18782;
        let r: u32 = 0xFFFFFFFE;
        self.m().i = self.i.wrapping_add(1) & (Self::Q_SIZE - 1);
        let t = a * *self.q.p().cast::<u32>().offset(self.i as isize) as usize + self.c as usize;
        self.m().c = (t >> 32) as u32;
        let mut x = (t as u32).wrapping_add(self.c);
        if x < self.c {
            x += 1;
            self.m().c = self.c.wrapping_add(1);
        }
        let p = self.q.p().cast::<u32>().offset(self.i as isize);
        *p.m() = r.wrapping_sub(x);
        *p
    }

    #[inline]
    pub unsafe fn next_with_max(&self, max: i32) -> u32 { rt::rem(self.next(), max as u32) }

    #[inline]
    pub unsafe fn next_with_threshold(&self, threshold: f64) -> bool {
        check!(threshold >= 0.0 && threshold <= 1.0, c"threshold >= 0.0 && threshold <= 1.0");
        if threshold == 1.0 {
            return true;
        }
        if threshold == 0.0 {
            return false;
        }
        let value = self.next() % 100000;
        threshold > value as f64 / 100000.0
    }

    pub const Q_SIZE: u32 = 4096;
}

pub const DEEP_DEPTH: i32 = 8 * 1024;

pub const SUPER_DEEP_DEPTH: i32 = 80 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Resource {
    pub base: ExternalStringResource,
    pub data: Ptr<u16>,
    pub length: usize,
}

rt::derives!(Resource, base: ExternalStringResource);

impl Resource {
    #[inline]
    pub unsafe fn new(data: Ptr<u16>, length: usize) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length };
        this.vptr = Ptr::new(rt::table!(RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceVtable {
    pub destroy: unsafe fn(*mut Resource),
    pub delete: unsafe fn(*mut Resource),
    pub is_cacheable: unsafe fn(*const Resource) -> bool,
    pub unaccount: unsafe fn(*mut Resource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const Resource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const Resource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut Resource),
    pub lock: unsafe fn(*const Resource),
    pub unlock: unsafe fn(*const Resource),
    pub data: unsafe fn(*const Resource) -> *const u16,
    pub length: unsafe fn(*const Resource) -> usize,
}

pub static RESOURCE_VTABLE: rt::Const<(rt::VTable<ResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
}

rt::derives!(OneByteResource, base: ExternalOneByteStringResource);

impl OneByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>, length: usize) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length };
        this.vptr = Ptr::new(rt::table!(ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ONE_BYTE_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResourceVtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub is_cacheable: unsafe fn(*const OneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteResource),
    pub lock: unsafe fn(*const OneByteResource),
    pub unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OneByteResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

pub unsafe fn initialize_building_blocks(
    isolate: Ptr<isolate::Isolate>,
    building_blocks: Ptr<Handle_2<String>>,
    bb_length: i32,
    long_blocks: bool,
    rng: Ptr<MyRandomNumberGenerator>,
) {
    // A list of pointers that we don't have any interest in cleaning up.
    // If they are reachable from a root then leak detection won't complain.
    let factory = isolate.factory();
    let v8_isolate = isolate.cast::<Isolate>();
    for i in 0..bb_length {
        let mut len = rng.next_with_max(16);
        let mut slice_head_chars: u32 = 0;
        let mut slice_tail_chars: u32 = 0;
        let mut slice_depth: u32 = 0;
        for _ in 0..3i32 {
            if rng.next_with_threshold(0.35) {
                slice_depth = slice_depth.wrapping_add(1);
            }
        }
        // Must truncate something for a slice string. Loop until
        // at least one end will be sliced.
        while slice_head_chars == 0 && slice_tail_chars == 0 {
            slice_head_chars = rng.next_with_max(15);
            slice_tail_chars = rng.next_with_max(12);
        }
        if long_blocks {
            // Generate building blocks which will never be merged
            len = len.wrapping_add(ConsString::MIN_LENGTH + 1);
        } else if len > 14 {
            len = len.wrapping_add(1234);
        }
        // Don't slice 0 length strings.
        if len == 0 {
            slice_depth = 0;
        }
        let slice_length = slice_depth.wrapping_mul(slice_head_chars.wrapping_add(slice_tail_chars));
        len = len.wrapping_add(slice_length);
        match rng.next_with_max(4) {
            0 => {
                rt::local!(buf, [u16; 2000]);
                for j in 0..len {
                    *buf.cast::<u16>().offset(j as isize).m() = rng.next_with_max(0x10000) as u16;
                }
                *building_blocks.offset(i as isize).m() = factory
                    .new_string_from_two_byte(Vector::with_data(buf.cast(), len as usize), AllocationType::Young)
                    .to_handle_checked();
                for j in 0..len {
                    check_eq!(
                        *buf.cast::<u16>().offset(j as isize),
                        building_blocks.offset(i as isize).get(j),
                        c"buf[j] == building_blocks[i]->Get(j)"
                    );
                }
            }
            1 => {
                rt::local!(buf, [i8; 2000]);
                for j in 0..len {
                    *buf.cast::<i8>().offset(j as isize).m() = rng.next_with_max(0x80) as i8;
                }
                *building_blocks.offset(i as isize).m() = factory
                    .new_string_from_one_byte(
                        one_byte_vector_with_length(buf.cast(), len as usize),
                        AllocationType::Young,
                    )
                    .to_handle_checked();
                for j in 0..len {
                    let _cmp =
                        cmp_eq_impl_i8(*buf.cast::<i8>().offset(j as isize), building_blocks.offset(i as isize).get(j));
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            2 => {
                let buf = new_array::<u16>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize).m() = rng.next_with_max(0x10000) as u16;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<Resource>()).cast::<Resource>(),
                    Resource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize).m() = Utils::open_handle_ptr(
                    Ptr::to(&mut v8_primitive::String::new_external_two_byte(v8_isolate, resource.cast()))
                        .to_local_checked()
                        .deref(),
                );
                for j in 0..len {
                    check_eq!(
                        *buf.offset(j as isize),
                        building_blocks.offset(i as isize).get(j),
                        c"buf[j] == building_blocks[i]->Get(j)"
                    );
                }
            }
            3 => {
                let buf = new_array::<i8>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize).m() = rng.next_with_max(0x80) as i8;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
                    OneByteResource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize).m() = Utils::open_handle_ptr(
                    Ptr::to(&mut v8_primitive::String::new_external_one_byte(v8_isolate, resource.cast()))
                        .to_local_checked()
                        .deref(),
                );
                for j in 0..len {
                    let _cmp = cmp_eq_impl_i8(*buf.offset(j as isize), building_blocks.offset(i as isize).get(j));
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            _ => {}
        }
        let mut j = slice_depth as i32;
        while j > 0 {
            *building_blocks.offset(i as isize).m() = factory.new_sub_string_handle(
                *building_blocks.offset(i as isize),
                slice_head_chars,
                building_blocks.offset(i as isize).length().wrapping_sub(slice_tail_chars),
            );
            j -= 1;
        }
        check!(
            len == building_blocks.offset(i as isize).length().wrapping_add(slice_length),
            c"len == building_blocks[i]->length() + slice_length"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringStats {
    pub leaves: i32,
    pub empty_leaves: i32,
    pub chars: i32,
    pub left_traversals: i32,
    pub right_traversals: i32,
}

impl ConsStringStats {
    #[inline]
    pub unsafe fn construct(&self) { self.reset(); }

    pub unsafe fn reset(&self) {
        self.m().leaves = 0;
        self.m().empty_leaves = 0;
        self.m().chars = 0;
        self.m().left_traversals = 0;
        self.m().right_traversals = 0;
    }

    pub unsafe fn verify_equal(&self, that: Ptr<Self>) {
        check_eq!(self.leaves, that.leaves, c"this->leaves_ == that.leaves_");
        check_eq!(self.empty_leaves, that.empty_leaves, c"this->empty_leaves_ == that.empty_leaves_");
        check_eq!(self.chars, that.chars, c"this->chars_ == that.chars_");
        check_eq!(self.left_traversals, that.left_traversals, c"this->left_traversals_ == that.left_traversals_");
        check_eq!(self.right_traversals, that.right_traversals, c"this->right_traversals_ == that.right_traversals_");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringGenerationData {
    pub isolate: Ptr<isolate::Isolate>,
    /// Input variables.
    pub early_termination_threshold: f64,
    pub leftness: f64,
    pub rightness: f64,
    pub empty_leaf_threshold: f64,
    pub max_leaves: i32,
    /// Cached data.
    pub building_blocks: [Handle_2<String>; ConsStringGenerationData::NUMBER_OF_BUILDING_BLOCKS as usize],
    pub empty_string: Tagged<String>,
    pub rng: MyRandomNumberGenerator,
    /// Stats.
    pub stats: ConsStringStats,
    pub early_terminations: i32,
}

impl ConsStringGenerationData {
    pub const NUMBER_OF_BUILDING_BLOCKS: i32 = 256;

    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>, long_blocks: bool) {
        self.m().isolate = isolate;
        rt::construct_array(
            self.building_blocks.p().cast::<Handle_2<String>>(),
            rt::len(self.building_blocks.p()),
            |e_1| *e_1.m() = Handle_2::<String>::new(),
        );
        self.m().empty_string = <Tagged<String>>::new();
        self.rng.construct();
        self.stats.construct();
        self.rng.init(0x5688C73E);
        initialize_building_blocks(
            self.isolate,
            self.building_blocks.p().cast(),
            Self::NUMBER_OF_BUILDING_BLOCKS,
            long_blocks,
            self.rng.p(),
        );
        self.empty_string.assign_internalized_string(ReadOnlyRoots::from_isolate(self.isolate).empty_string());
        self.reset();
    }

    #[inline]
    pub unsafe fn block(&self, offset: u32) -> Handle_2<String> {
        *self
            .building_blocks
            .p()
            .cast::<Handle_2<String>>()
            .offset((offset % Self::NUMBER_OF_BUILDING_BLOCKS as u32) as isize)
    }

    #[inline]
    pub unsafe fn block_i32(&self, offset: i32) -> Handle_2<String> {
        check_ge!(offset, 0, c"offset >= 0");
        *self.building_blocks.p().cast::<Handle_2<String>>().offset((offset % Self::NUMBER_OF_BUILDING_BLOCKS) as isize)
    }

    pub unsafe fn reset(&self) {
        self.m().early_termination_threshold = 0.01;
        self.m().leftness = 0.75;
        self.m().rightness = 0.75;
        self.m().empty_leaf_threshold = 0.02;
        self.m().max_leaves = 1000;
        self.stats.reset();
        self.m().early_terminations = 0;
        self.rng.init(0x5688C73E);
    }
}

pub unsafe fn accumulate_stats(cons_string: Tagged<ConsString>, stats: Ptr<ConsStringStats>) {
    let left_length = cons_string.first().length();
    let right_length = cons_string.second().length();
    check!(
        cons_string.length() == left_length.wrapping_add(right_length),
        c"cons_string->length() == left_length + right_length"
    );
    // Check left side.
    let left_is_cons = is_cons_string(cons_string.first().base);
    if left_is_cons {
        stats.m().left_traversals = stats.left_traversals.wrapping_add(1);
        accumulate_stats(cast::<ConsString, String, _, _>(cons_string.first()), stats);
    } else {
        let _cmp = cmp_ne_impl_u32(left_length, 0);
        rt::check!(_cmp, v8_fatal, c"left_length != 0");
        stats.m().leaves = stats.leaves.wrapping_add(1);
        stats.m().chars = stats.chars.wrapping_add(left_length as i32);
    }
    // Check right side.
    if is_cons_string(cons_string.second().base) {
        stats.m().right_traversals = stats.right_traversals.wrapping_add(1);
        accumulate_stats(cast::<ConsString, String, _, _>(cons_string.second()), stats);
    } else {
        if right_length == 0 {
            stats.m().empty_leaves = stats.empty_leaves.wrapping_add(1);
            check!(!left_is_cons, c"!left_is_cons");
        }
        stats.m().leaves = stats.leaves.wrapping_add(1);
        stats.m().chars = stats.chars.wrapping_add(right_length as i32);
    }
}

pub unsafe fn accumulate_stats_string(cons_string: DirectHandle<String>, stats: Ptr<ConsStringStats>) {
    if is_cons_string(cons_string.deref().base) {
        accumulate_stats(cast::<ConsString, String, _, _>(cons_string.deref()), stats);
        return;
    }
    // This string got flattened by gc.
    stats.m().chars = stats.chars.wrapping_add(cons_string.length() as i32);
}

pub unsafe fn accumulate_stats_with_operator(cons_string: Tagged<ConsString>, stats: Ptr<ConsStringStats>) {
    rt::local!(iter = ConsStringIterator::construct_with_cons_string(cons_string, 0));
    let mut offset: u32 = 0;
    let mut string = iter.next(offset.p());
    while !string.base.is_null() {
        // Accumulate stats.
        check_eq_4!(0, offset, c"0 == offset");
        stats.m().leaves = stats.leaves.wrapping_add(1);
        stats.m().chars = stats.chars.wrapping_add(string.length() as i32);
        string = iter.next(offset.p());
    }
}

pub unsafe fn verify_cons_string(root: DirectHandle<String>, data: Ptr<ConsStringGenerationData>) {
    // Verify basic data.
    check!(is_cons_string(root.deref().base), c"IsConsString(*root)");
    check_eq_3!(root.length(), data.stats.chars, c"root->length() == data->stats_.chars_");
    // Recursive verify.
    rt::local!(stats = ConsStringStats::construct());
    accumulate_stats(cast::<ConsString, String, _, _>(root.deref()), stats);
    stats.verify_equal(data.stats.p());
    // Iteratively verify.
    stats.reset();
    accumulate_stats_with_operator(cast::<ConsString, String, _, _>(root.deref()), stats);
    // Don't see these. Must copy over.
    stats.m().empty_leaves = data.stats.empty_leaves;
    stats.m().left_traversals = data.stats.left_traversals;
    stats.m().right_traversals = data.stats.right_traversals;
    // Adjust total leaves to compensate.
    stats.m().leaves = stats.leaves.wrapping_add(stats.empty_leaves);
    stats.verify_equal(data.stats.p());
}

pub unsafe fn construct_random_string(data: Ptr<ConsStringGenerationData>, max_recursion: u32) -> Handle_2<String> {
    let isolate = data.isolate;
    let factory = isolate.factory();
    // Compute termination characteristics.
    let mut terminate = false;
    let flat = data.rng.next_with_threshold(data.empty_leaf_threshold);
    let terminate_early = data.rng.next_with_threshold(data.early_termination_threshold);
    if terminate_early {
        data.m().early_terminations = data.early_terminations.wrapping_add(1);
    }
    // The obvious condition.
    terminate |= max_recursion == 0;
    // Flat cons string terminate by definition.
    terminate |= flat;
    // Cap for max leaves.
    terminate |= data.stats.leaves >= data.max_leaves;
    // Roll the dice.
    terminate |= terminate_early;
    // Compute termination characteristics for each side.
    let terminate_left = terminate || !data.rng.next_with_threshold(data.leftness);
    let terminate_right = terminate || !data.rng.next_with_threshold(data.rightness);
    // Generate left string.
    let mut left = Handle_2::<String>::new();
    if terminate_left {
        left = data.block(data.rng.next());
        data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
        data.m().stats.chars = data.stats.chars.wrapping_add(left.length() as i32);
    } else {
        data.m().stats.left_traversals = data.stats.left_traversals.wrapping_add(1);
    }
    // Generate right string.
    let mut right = Handle_2::<String>::new();
    if terminate_right {
        right = data.block(data.rng.next());
        data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
        data.m().stats.chars = data.stats.chars.wrapping_add(right.length() as i32);
    } else {
        data.m().stats.right_traversals = data.stats.right_traversals.wrapping_add(1);
    }
    // Generate the necessary sub-nodes recursively.
    if !terminate_right {
        // Need to balance generation fairly.
        if !terminate_left && data.rng.next_with_threshold(0.5) {
            left = construct_random_string(data, max_recursion.wrapping_sub(1));
        }
        right = construct_random_string(data, max_recursion.wrapping_sub(1));
    }
    if !terminate_left && left.base.is_null() {
        left = construct_random_string(data, max_recursion.wrapping_sub(1));
    }
    // Build the cons string.
    let root = factory.new_cons_string_left_handle(left, right, AllocationType::Young).to_handle_checked();
    check!(is_cons_string(root.deref().base) && !root.is_flat(), c"IsConsString(*root) && !root->IsFlat()");
    // Special work needed for flat string.
    if flat {
        data.m().stats.empty_leaves = data.stats.empty_leaves.wrapping_add(1);
        String::flatten_isolate_string_handle(isolate, root, AllocationType::Young);
        check!(is_cons_string(root.deref().base) && root.is_flat(), c"IsConsString(*root) && root->IsFlat()");
    }
    root
}

pub unsafe fn construct_left(data: Ptr<ConsStringGenerationData>, depth: i32) -> Handle_2<String> {
    let factory = data.isolate.factory();
    let mut answer =
        factory.new_string_from_static_chars::<1>(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), AllocationType::Young);
    data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
    for i in 0..depth {
        let block = data.block_i32(i);
        let next = factory.new_cons_string_left_handle(answer, block, AllocationType::Young).to_handle_checked();
        if is_cons_string(next.deref().base) {
            data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
        }
        data.m().stats.chars = data.stats.chars.wrapping_add(block.length() as i32);
        answer = next;
    }
    data.m().stats.left_traversals = data.stats.leaves.wrapping_sub(2);
    answer
}

pub unsafe fn construct_right(data: Ptr<ConsStringGenerationData>, depth: i32) -> Handle_2<String> {
    let factory = data.isolate.factory();
    let mut answer =
        factory.new_string_from_static_chars::<1>(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), AllocationType::Young);
    data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
    let mut i = depth.wrapping_sub(1);
    while i >= 0 {
        let block = data.block_i32(i);
        let next = factory.new_cons_string_left_handle(block, answer, AllocationType::Young).to_handle_checked();
        if is_cons_string(next.deref().base) {
            data.m().stats.leaves = data.stats.leaves.wrapping_add(1);
        }
        data.m().stats.chars = data.stats.chars.wrapping_add(block.length() as i32);
        answer = next;
        i -= 1;
    }
    data.m().stats.right_traversals = data.stats.leaves.wrapping_sub(2);
    answer
}

pub unsafe fn construct_balanced_helper(data: Ptr<ConsStringGenerationData>, from: i32, to: i32) -> Handle_2<String> {
    let factory = data.isolate.factory();
    check!(to > from, c"to > from");
    if to.wrapping_sub(from) == 1 {
        data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(from).length() as i32);
        return data.block_i32(from);
    }
    if to.wrapping_sub(from) == 2 {
        data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(from).length() as i32);
        data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(from + 1).length() as i32);
        return factory
            .new_cons_string_left_handle(data.block_i32(from), data.block_i32(from + 1), AllocationType::Young)
            .to_handle_checked();
    }
    let part1 = construct_balanced_helper(data, from, from.wrapping_add(to.wrapping_sub(from) / 2));
    let part2 = construct_balanced_helper(data, from.wrapping_add(to.wrapping_sub(from) / 2), to);
    if is_cons_string(part1.deref().base) {
        data.m().stats.left_traversals = data.stats.left_traversals.wrapping_add(1);
    }
    if is_cons_string(part2.deref().base) {
        data.m().stats.right_traversals = data.stats.right_traversals.wrapping_add(1);
    }
    factory.new_cons_string_left_handle(part1, part2, AllocationType::Young).to_handle_checked()
}

pub unsafe fn construct_balanced(data: Ptr<ConsStringGenerationData>, depth: i32) -> Handle_2<String> {
    let string = construct_balanced_helper(data, 0, depth);
    data.m().stats.leaves = data.stats.left_traversals.wrapping_add(data.stats.right_traversals).wrapping_add(2);
    string
}

pub unsafe fn traverse(s1: DirectHandle<String>, s2: DirectHandle<String>) {
    let mut i: i32 = 0;
    rt::object!(character_stream_1 = StringCharacterStream::construct(s1.deref(), 0));
    rt::object!(character_stream_2 = StringCharacterStream::construct(s2.deref(), 0));
    while character_stream_1.has_more() {
        check!(character_stream_2.has_more(), c"character_stream_2.HasMore()");
        let c = character_stream_1.get_next();
        check_eq!(c, character_stream_2.get_next(), c"c == character_stream_2.GetNext()");
        i = i.wrapping_add(1);
    }
    check!(!character_stream_1.has_more(), c"!character_stream_1.HasMore()");
    check!(!character_stream_2.has_more(), c"!character_stream_2.HasMore()");
    check_eq_3!(s1.length(), i, c"s1->length() == i");
    check_eq_3!(s2.length(), i, c"s2->length() == i");
}

pub unsafe fn traverse_first(s1: DirectHandle<String>, s2: DirectHandle<String>, chars: i32) {
    let mut i: i32 = 0;
    rt::object!(character_stream_1 = StringCharacterStream::construct(s1.deref(), 0));
    rt::object!(character_stream_2 = StringCharacterStream::construct(s2.deref(), 0));
    while character_stream_1.has_more() && i < chars {
        check!(character_stream_2.has_more(), c"character_stream_2.HasMore()");
        let c = character_stream_1.get_next();
        check_eq!(c, character_stream_2.get_next(), c"c == character_stream_2.GetNext()");
        i += 1;
    }
    s1.get(s1.length().wrapping_sub(1));
    s2.get(s2.length().wrapping_sub(1));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTraverseTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestTraverseTest, base: TestWithContext);

impl StringsTestTraverseTest {
    pub unsafe fn test_body(&self) {
        rt::printf(c"TestTraverse\n".p(), rt::va!());
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        rt::local!(data = ConsStringGenerationData::construct(isolate, false));
        let flat = construct_balanced(data, DEEP_DEPTH);
        String::flatten_isolate_string_handle(isolate, flat, AllocationType::Young);
        let left_asymmetric = construct_left(data, DEEP_DEPTH);
        let right_asymmetric = construct_right(data, DEEP_DEPTH);
        let symmetric = construct_balanced(data, DEEP_DEPTH);
        rt::printf(c"1\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(symmetric));
        rt::printf(c"2\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(left_asymmetric));
        rt::printf(c"3\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(right_asymmetric));
        rt::printf(c"4\n".p(), rt::va!());
        let left_deep_asymmetric = construct_left(data, SUPER_DEEP_DEPTH);
        let right_deep_asymmetric = <DirectHandle<String>>::from_handle(construct_right(data, SUPER_DEEP_DEPTH));
        rt::printf(c"5\n".p(), rt::va!());
        traverse_first(
            DirectHandle::from_handle(left_asymmetric),
            DirectHandle::from_handle(left_deep_asymmetric),
            1050,
        );
        rt::printf(c"6\n".p(), rt::va!());
        traverse_first(DirectHandle::from_handle(left_asymmetric), right_deep_asymmetric, 65536);
        rt::printf(c"7\n".p(), rt::va!());
        String::flatten_isolate_string_handle(isolate, left_asymmetric, AllocationType::Young);
        rt::printf(c"10\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(left_asymmetric));
        rt::printf(c"11\n".p(), rt::va!());
        String::flatten_isolate_string_handle(isolate, right_asymmetric, AllocationType::Young);
        rt::printf(c"12\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(right_asymmetric));
        rt::printf(c"14\n".p(), rt::va!());
        String::flatten_isolate_string_handle(isolate, symmetric, AllocationType::Young);
        rt::printf(c"15\n".p(), rt::va!());
        traverse(DirectHandle::from_handle(flat), DirectHandle::from_handle(symmetric));
        rt::printf(c"16\n".p(), rt::va!());
        String::flatten_isolate_string_handle(isolate, left_deep_asymmetric, AllocationType::Young);
        rt::printf(c"18\n".p(), rt::va!());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Traverse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    569,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                569,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                569,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestTraverseTest>(TestFactoryImpl::<
                    StringsTestTraverseTest,
                >::new_strings_test_traverse_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestTraverseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_TRAVERSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTraverseTestVtable {
    pub destroy: unsafe fn(*mut StringsTestTraverseTest),
    pub delete: unsafe fn(*mut StringsTestTraverseTest),
    pub set_up: unsafe fn(*mut StringsTestTraverseTest),
    pub tear_down: unsafe fn(*mut StringsTestTraverseTest),
    pub test_body: unsafe fn(*mut StringsTestTraverseTest),
    pub setup: unsafe fn(*mut StringsTestTraverseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_TRAVERSE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestTraverseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestTraverseTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestConsStringWithEmptyFirstFlattenTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestConsStringWithEmptyFirstFlattenTest, base: TestWithContext);

impl StringsTestConsStringWithEmptyFirstFlattenTest {
    pub unsafe fn test_body(&self) {
        rt::printf(c"ConsStringWithEmptyFirstFlatten\n".p(), rt::va!());
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let isolate = TestWithIsolate::i_isolate(self);
        let initial_fst = isolate.factory().new_string_from_ascii_checked(c"fst012345".p(), AllocationType::Young);
        let initial_snd = isolate.factory().new_string_from_ascii_checked(c"snd012345".p(), AllocationType::Young);
        let str_ = isolate
            .factory()
            .new_cons_string_left_handle(initial_fst, initial_snd, AllocationType::Young)
            .to_handle_checked();
        check!(is_cons_string(str_.deref().base), c"IsConsString(*str)");
        let cons = cast::<ConsString, String, _, Handle_2<ConsString>>(str_);
        let initial_length = cons.length() as i32;
        // set_first / set_second does not update the length (which the heap verifier
        // checks), so we need to ensure the length stays the same.

        let new_fst = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
        let new_snd = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"snd012345012345678".p(), AllocationType::Young),
        );
        cons.set_first(new_fst.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cons.set_second(new_snd.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        check!(!cons.is_flat(), c"!cons->IsFlat()");
        check_eq_4!(
            initial_length,
            new_fst.length().wrapping_add(new_snd.length()),
            c"initial_length == new_fst->length() + new_snd->length()"
        );
        check_eq_4!(initial_length, cons.length(), c"initial_length == cons->length()");
        // Make sure Flatten doesn't alloc a new string.
        let flat = <DirectHandle<String>>::from_handle(String::flatten_isolate_cons_string_handle(
            isolate,
            cons,
            AllocationType::Young,
        ));
        check!(flat.is_flat(), c"flat->IsFlat()");
        check_eq_4!(initial_length, flat.length(), c"initial_length == flat->length()");
    }
}

pub static STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_cons_string_with_empty_first_flatten_test_test_info() {
    *STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConsStringWithEmptyFirstFlatten".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 610)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 610), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 610), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestConsStringWithEmptyFirstFlattenTest>(TestFactoryImpl::<StringsTestConsStringWithEmptyFirstFlattenTest>::new_strings_test_cons_string_with_empty_first_flatten_test())).0).release().cast())
    };
}

impl StringsTestConsStringWithEmptyFirstFlattenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestConsStringWithEmptyFirstFlattenTestVtable {
    pub destroy: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub delete: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub set_up: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub tear_down: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub test_body: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub setup: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestConsStringWithEmptyFirstFlattenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestConsStringWithEmptyFirstFlattenTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn verify_character_stream(flat_string: Tagged<String>, cons_string: Tagged<String>) {
    // Do not want to test ConString traversal on flat string.
    check!(
        flat_string.is_flat() && !is_cons_string(flat_string.base),
        c"flat_string->IsFlat() && !IsConsString(flat_string)"
    );
    check!(is_cons_string(cons_string.base), c"IsConsString(cons_string)");
    // TODO(dcarney) Test stream reset as well.
    let length = flat_string.length() as i32;
    // Iterate start search in multiple places in the string.
    let outer_iterations: i32 = if length > 20 { 20 } else { length };
    let mut j: i32 = 0;
    while j <= outer_iterations {
        {
            let mut offset: i32 = rt::div(length.wrapping_mul(j), outer_iterations);
            if offset < 0 {
                offset = 0;
            }
            // Want to test the offset == length case.
            if offset > length {
                offset = length;
            }
            rt::object!(flat_stream = StringCharacterStream::construct(flat_string, offset as u32));
            rt::object!(cons_stream = StringCharacterStream::construct(cons_string, offset as u32));
            for i in offset..length {
                let c = flat_string.get(i as u32);
                check!(flat_stream.has_more(), c"flat_stream.HasMore()");
                check!(cons_stream.has_more(), c"cons_stream.HasMore()");
                check_eq!(c, flat_stream.get_next(), c"c == flat_stream.GetNext()");
                check_eq!(c, cons_stream.get_next(), c"c == cons_stream.GetNext()");
            }
            check!(!flat_stream.has_more(), c"!flat_stream.HasMore()");
            check!(!cons_stream.has_more(), c"!cons_stream.HasMore()");
        }
        j = j.wrapping_add(1);
    }
}

pub unsafe fn test_string_character_stream(
    isolate: Ptr<isolate::Isolate>,
    build: Option<unsafe fn(i32, *mut ConsStringGenerationData) -> DirectHandle<String>>,
    test_cases: i32,
) {
    rt::object!(gc_global = FlagScope::<bool>::construct(V8_FLAGS.p().gc_global.p(), true));
    let _outer_scope = rt::scoped(handles::HandleScope::new(isolate));
    rt::local!(data = ConsStringGenerationData::construct(isolate, true));
    for i in 0..test_cases {
        rt::printf(c"%d\n".p(), rt::va!(i));
        let _inner_scope = rt::scoped(handles::HandleScope::new(isolate));
        let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(isolate.heap_mut()));
        // Build flat version of cons string.
        let flat_string: DirectHandle<String> = rt::known(build)(i, data.raw());
        rt::local!(flat_string_stats = ConsStringStats::construct());
        accumulate_stats_string(flat_string, flat_string_stats);
        // Flatten string.
        String::flatten_isolate_string_direct_handle(isolate, flat_string, AllocationType::Young);
        // Build unflattened version of cons string to test.
        let cons_string: DirectHandle<String> = rt::known(build)(i, data.raw());
        rt::local!(cons_string_stats = ConsStringStats::construct());
        accumulate_stats_string(cons_string, cons_string_stats);
        // Full verify of cons string.
        cons_string_stats.verify_equal(flat_string_stats);
        cons_string_stats.verify_equal(data.stats.p());
        verify_cons_string(cons_string, data);
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        let flat_string_ptr: Tagged<String> = if is_cons_string(flat_string.deref().base) {
            cast::<ConsString, String, _, Tagged<ConsString>>(flat_string.deref()).first()
        } else {
            flat_string.deref()
        };
        verify_character_stream(flat_string_ptr, cons_string.deref());
    }
}

pub const CHARACTER_STREAM_NON_RANDOM_CASES: i32 = 8;

pub unsafe fn build_edge_case_cons_string_plain(p0: i32, p1: *mut ConsStringGenerationData) -> DirectHandle<String> {
    build_edge_case_cons_string(p0, Ptr::new(p1))
}

pub unsafe fn build_edge_case_cons_string(test_case: i32, data: Ptr<ConsStringGenerationData>) -> DirectHandle<String> {
    let isolate = data.isolate;
    let factory = isolate.factory();
    data.reset();
    match test_case {
        0 => return DirectHandle::from_handle(construct_balanced(data, 71)),
        1 => return DirectHandle::from_handle(construct_left(data, 71)),
        2 => return DirectHandle::from_handle(construct_right(data, 71)),
        3 => return DirectHandle::from_handle(construct_left(data, 10)),
        4 => return DirectHandle::from_handle(construct_right(data, 10)),
        5 => {
            // 2 element balanced tree.
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(0).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(1).length() as i32);
            data.m().stats.leaves = data.stats.leaves.wrapping_add(2);
            return DirectHandle::from_handle(
                factory
                    .new_cons_string_left_handle(data.block_i32(0), data.block_i32(1), AllocationType::Young)
                    .to_handle_checked(),
            );
        }
        6 => {
            // Simple flattened tree.
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(0).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(1).length() as i32);
            data.m().stats.leaves = data.stats.leaves.wrapping_add(2);
            data.m().stats.empty_leaves = data.stats.empty_leaves.wrapping_add(1);
            let string = factory
                .new_cons_string_left_handle(data.block_i32(0), data.block_i32(1), AllocationType::Young)
                .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
            return DirectHandle::from_handle(string);
        }
        7 => {
            // Left node flattened.
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(0).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(1).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(2).length() as i32);
            data.m().stats.leaves = data.stats.leaves.wrapping_add(3);
            data.m().stats.empty_leaves = data.stats.empty_leaves.wrapping_add(1);
            data.m().stats.left_traversals = data.stats.left_traversals.wrapping_add(1);
            let left = factory
                .new_cons_string_left_handle(data.block_i32(0), data.block_i32(1), AllocationType::Young)
                .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, left, AllocationType::Young);
            return DirectHandle::from_handle(
                factory.new_cons_string_left_handle(left, data.block_i32(2), AllocationType::Young).to_handle_checked(),
            );
        }
        8 => {
            // Left node and right node flattened.
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(0).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(1).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(2).length() as i32);
            data.m().stats.chars = data.stats.chars.wrapping_add(data.block_i32(3).length() as i32);
            data.m().stats.leaves = data.stats.leaves.wrapping_add(4);
            data.m().stats.empty_leaves = data.stats.empty_leaves.wrapping_add(2);
            data.m().stats.left_traversals = data.stats.left_traversals.wrapping_add(1);
            data.m().stats.right_traversals = data.stats.right_traversals.wrapping_add(1);
            let left = factory
                .new_cons_string_left_handle(data.block_i32(0), data.block_i32(1), AllocationType::Young)
                .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, left, AllocationType::Young);
            let right = factory
                .new_cons_string_left_handle(data.block_i32(2), data.block_i32(2), AllocationType::Young)
                .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, right, AllocationType::Young);
            return DirectHandle::from_handle(
                factory.new_cons_string_left_handle(left, right, AllocationType::Young).to_handle_checked(),
            );
        }
        _ => {}
    }
    unreachable!()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamEdgeCasesTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringCharacterStreamEdgeCasesTest, base: TestWithContext);

impl StringsTestStringCharacterStreamEdgeCasesTest {
    pub unsafe fn test_body(&self) {
        rt::printf(c"TestStringCharacterStreamEdgeCases\n".p(), rt::va!());
        test_string_character_stream(
            TestWithIsolate::i_isolate(self),
            Some(build_edge_case_cons_string_plain),
            CHARACTER_STREAM_NON_RANDOM_CASES,
        );
    }
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_character_stream_edge_cases_test_test_info() {
    *STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringCharacterStreamEdgeCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 798)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 798), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 798), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringCharacterStreamEdgeCasesTest>(TestFactoryImpl::<StringsTestStringCharacterStreamEdgeCasesTest>::new_strings_test_string_character_stream_edge_cases_test())).0).release().cast())
    };
}

impl StringsTestStringCharacterStreamEdgeCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamEdgeCasesTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub delete: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub set_up: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub tear_down: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub test_body: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub setup: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringCharacterStreamEdgeCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestStringCharacterStreamEdgeCasesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub const BALANCES: i32 = 3;

pub const TREE_LENGTHS: i32 = 4;

pub const EMPTY_LEAVES: i32 = 4;

pub const UNIQUE_RANDOM_PARAMETERS: i32 = BALANCES * TREE_LENGTHS * EMPTY_LEAVES;

pub unsafe fn initialize_generation_data(mut test_case: i32, data: Ptr<ConsStringGenerationData>) {
    // Clear the settings and reinit the rng.
    data.reset();
    // Spin up the rng to a known location that is unique per test.
    for _ in 0..test_case.wrapping_mul(PER_TEST_JUMP) {
        data.rng.next();
    }
    // Choose balanced, left or right heavy trees.
    match test_case % BALANCES {
        0 => {
            // Nothing to do.  Already balanced.
        }
        1 => {
            // Left balanced.
            data.m().leftness = 0.90;
            data.m().rightness = 0.15;
        }
        2 => {
            // Right balanced.
            data.m().leftness = 0.15;
            data.m().rightness = 0.90;
        }
        _ => {
            unreachable!();
        }
    }
    // Must remove the influence of the above decision.
    test_case /= BALANCES;
    // Choose tree length.
    match test_case % TREE_LENGTHS {
        0 => {
            data.m().max_leaves = 16;
            data.m().early_termination_threshold = 0.2;
        }
        1 => {
            data.m().max_leaves = 50;
            data.m().early_termination_threshold = 0.05;
        }
        2 => {
            data.m().max_leaves = 500;
            data.m().early_termination_threshold = 0.03;
        }
        3 => {
            data.m().max_leaves = 5000;
            data.m().early_termination_threshold = 0.001;
        }
        _ => {
            unreachable!();
        }
    }
    // Must remove the influence of the above decision.
    test_case /= TREE_LENGTHS;
    // Choose how much we allow empty nodes, including not at all.
    data.m().empty_leaf_threshold = 0.03 * (test_case % EMPTY_LEAVES) as f64;
}

/// Spin up the rng to a known location that is unique per test.
pub const PER_TEST_JUMP: i32 = 501;

pub unsafe fn build_random_cons_string_plain(p0: i32, p1: *mut ConsStringGenerationData) -> DirectHandle<String> {
    build_random_cons_string(p0, Ptr::new(p1))
}

pub unsafe fn build_random_cons_string(test_case: i32, data: Ptr<ConsStringGenerationData>) -> DirectHandle<String> {
    initialize_generation_data(test_case, data);
    DirectHandle::from_handle(construct_random_string(data, 200))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamRandomTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringCharacterStreamRandomTest, base: TestWithContext);

impl StringsTestStringCharacterStreamRandomTest {
    pub unsafe fn test_body(&self) {
        rt::printf(c"StringCharacterStreamRandom\n".p(), rt::va!());
        test_string_character_stream(
            TestWithIsolate::i_isolate(self),
            Some(build_random_cons_string_plain),
            UNIQUE_RANDOM_PARAMETERS * 7,
        );
    }
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_character_stream_random_test_test_info() {
    *STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringCharacterStreamRandom".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 873)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 873), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 873), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringCharacterStreamRandomTest>(TestFactoryImpl::<StringsTestStringCharacterStreamRandomTest>::new_strings_test_string_character_stream_random_test())).0).release().cast())
    };
}

impl StringsTestStringCharacterStreamRandomTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamRandomTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub delete: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub set_up: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub tear_down: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub test_body: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub setup: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringCharacterStreamRandomTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestStringCharacterStreamRandomTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub const DEEP_ONE_BYTE_DEPTH: i32 = 100000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestDeepOneByteTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestDeepOneByteTest, base: TestWithContext);

impl StringsTestDeepOneByteTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let foo = new_array::<i8>(DEEP_ONE_BYTE_DEPTH as usize);
        for i in 0..DEEP_ONE_BYTE_DEPTH {
            *foo.offset(i as isize).m() = *c"foo ".p().offset((i % 4) as isize);
        }
        let mut string = factory
            .new_string_from_one_byte(
                one_byte_vector_with_length(foo, DEEP_ONE_BYTE_DEPTH as usize),
                AllocationType::Young,
            )
            .to_handle_checked();
        let foo_string =
            factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"foo\0")), AllocationType::Young);
        let mut i: i32 = 0;
        while i < DEEP_ONE_BYTE_DEPTH {
            string = factory.new_cons_string_left_handle(string, foo_string, AllocationType::Young).to_handle_checked();
            i += 10;
        }
        let flat_string =
            factory.new_cons_string_left_handle(string, foo_string, AllocationType::Young).to_handle_checked();
        String::flatten_isolate_string_handle(isolate, flat_string, AllocationType::Young);
        for _ in 0..500i32 {
            traverse_first(
                DirectHandle::from_handle(flat_string),
                DirectHandle::from_handle(string),
                DEEP_ONE_BYTE_DEPTH,
            );
        }
        delete_array(foo);
    }
}

pub static STRINGS_TEST_DEEP_ONE_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_deep_one_byte_test_test_info() {
    *STRINGS_TEST_DEEP_ONE_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeepOneByte".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    881,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                881,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                881,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestDeepOneByteTest>(
                    TestFactoryImpl::<StringsTestDeepOneByteTest>::new_strings_test_deep_one_byte_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestDeepOneByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_DEEP_ONE_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestDeepOneByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub delete: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub set_up: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub tear_down: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub test_body: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub setup: unsafe fn(*mut StringsTestDeepOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_DEEP_ONE_BYTE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestDeepOneByteTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestDeepOneByteTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestUtf8ConversionTest, base: TestWithContext);

impl StringsTestUtf8ConversionTest {
    pub unsafe fn test_body(&self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // A simple one-byte string
        let one_byte_string = c"abcdef12345".p();
        let len = Ptr::to(&mut v8_primitive::String::new_from_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            one_byte_string,
            NewStringType::Normal,
            rt::strlen(one_byte_string) as i32,
        ))
        .to_local_checked()
        .utf8_length(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self));
        check_eq!(rt::strlen(one_byte_string), len, c"strlen(one_byte_string) == len");
        // A mixed one-byte and two-byte string
        // U+02E4 -> CB A4
        // U+0064 -> 64
        // U+12E4 -> E1 8B A4
        // U+0030 -> 30
        // U+3045 -> E3 81 85
        // The characters we expect to be output
        // The number of bytes expected to be written for each length
        let mixed = Ptr::to(&mut v8_primitive::String::new_from_two_byte(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            MIXED_STRING.p().cast(),
            NewStringType::Normal,
            5,
        ))
        .to_local_checked();
        check_eq_2!(
            10,
            mixed.utf8_length(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self
            )),
            c"10 == mixed->Utf8Length(v8_isolate())"
        );
        // Try encoding the string with all capacities
        rt::local!(buffer, [i8; 11]);
        let no_char: i8 = -1;
        let mut i: i32 = 0;
        while i <= 10 {
            // Clear the buffer before reusing it
            for j in 0..11i32 {
                *buffer.cast::<i8>().offset(j as isize).m() = no_char;
            }
            let written = mixed.write_utf8(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                buffer.cast(),
                i as usize,
                WriteFlags::NONE as i32,
                Ptr::null(),
            );
            let _cmp = *TEST_BODY_LENGTHS.p().cast::<u32>().offset(i as isize) as usize == written;
            rt::check!(_cmp, v8_fatal, c"lengths[i] == written");
            // Check that the contents are correct
            for j in 0..*TEST_BODY_LENGTHS.p().cast::<u32>().offset(i as isize) {
                check_eq!(
                    *AS_UTF8.p().cast::<u8>().offset(j as isize),
                    *buffer.cast::<i8>().offset(j as isize) as u8,
                    c"as_utf8[j] == static_cast<unsigned char>(buffer[j])"
                );
            }
            // Check that the rest of the buffer hasn't been touched
            for j in *TEST_BODY_LENGTHS.p().cast::<u32>().offset(i as isize)..11 {
                check_eq!(no_char, *buffer.cast::<i8>().offset(j as isize), c"kNoChar == buffer[j]");
            }
            i += 1;
        }
    }
}

pub static STRINGS_TEST_UTF8_CONVERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_utf8_conversion_test_test_info() {
    *STRINGS_TEST_UTF8_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utf8Conversion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    908,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                908,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                908,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestUtf8ConversionTest>(
                    TestFactoryImpl::<StringsTestUtf8ConversionTest>::new_strings_test_utf8_conversion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// A mixed one-byte and two-byte string
/// U+02E4 -> CB A4
/// U+0064 -> 64
/// U+12E4 -> E1 8B A4
/// U+0030 -> 30
/// U+3045 -> E3 81 85
pub static MIXED_STRING: rt::Const<[u16; 5]> = rt::Const::new([0x02E4, 0x0064, 0x12E4, 0x0030, 0x3045]);

/// The characters we expect to be output
pub static AS_UTF8: rt::Const<[u8; 10]> = rt::Const::new([0xCB, 0xA4, 0x64, 0xE1, 0x8B, 0xA4, 0x30, 0xE3, 0x81, 0x85]);

/// The number of bytes expected to be written for each length
pub static TEST_BODY_LENGTHS: rt::Const<[u32; 11]> = rt::Const::new([0, 0, 2, 3, 3, 3, 6, 7, 7, 7, 10]);

impl StringsTestUtf8ConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_UTF8_CONVERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionTestVtable {
    pub destroy: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub delete: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub set_up: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub tear_down: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub test_body: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub setup: unsafe fn(*mut StringsTestUtf8ConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_UTF8_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestUtf8ConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestUtf8ConversionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionPerfTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestUtf8ConversionPerfTest, base: TestWithContext);

impl StringsTestUtf8ConversionPerfTest {
    pub unsafe fn test_body(&self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let ascii_string = TestWithIsolate::run_js(self, c"'abc'.repeat(1E6)".p()).as_string();
        let one_byte_string = TestWithIsolate::run_js(self, c"'\\u0255\\u0254\\u0253'.repeat(1E6)".p()).as_string();
        let two_byte_string = TestWithIsolate::run_js(self, c"'\\u2255\\u2254\\u2253'.repeat(1E6)".p()).as_string();
        let surrogate_string = TestWithIsolate::run_js(self, c"'\\u{12345}\\u2244'.repeat(1E6)".p()).as_string();
        let size: i32 = rt::f64_to_i32(1E7f64);
        let buffer = rt::operator_new_array(rt::array_size::<i8>(4i32.wrapping_mul(size) as usize, 0)).cast::<i8>();
        let timer = ElapsedTimer::new();
        timer.start();
        ascii_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"ascii string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        ascii_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"ascii string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        ascii_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"ascii string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        one_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"one byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        one_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"one byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        one_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"one byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        two_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"two byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        two_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"two byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        two_byte_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"two byte string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        surrogate_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"surrogate string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        surrogate_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"surrogate string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        let timer = ElapsedTimer::new();
        timer.start();
        surrogate_string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            Ptr::null(),
        );
        rt::printf(c"surrogate string %0.3f\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        timer.stop();
        if !buffer.is_null() {
            rt::operator_delete_array(buffer.cast::<rt::c_void>());
        }
    }
}

pub static STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_utf8_conversion_perf_test_test_info() {
    *STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utf8ConversionPerf".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    953,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                953,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                953,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestUtf8ConversionPerfTest>(
                    TestFactoryImpl::<StringsTestUtf8ConversionPerfTest>::new_strings_test_utf8_conversion_perf_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestUtf8ConversionPerfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionPerfTestVtable {
    pub destroy: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub delete: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub set_up: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub tear_down: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub test_body: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub setup: unsafe fn(*mut StringsTestUtf8ConversionPerfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestUtf8ConversionPerfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestUtf8ConversionPerfTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalShortStringAddTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestExternalShortStringAddTest, base: TestWithContext);

impl StringsTestExternalShortStringAddTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Make sure we cover all always-flat lengths and at least one above.
        let _cmp = cmp_gt_impl(MAX_LENGTH, ConsString::MIN_LENGTH);
        rt::check!(_cmp, v8_fatal, c"kMaxLength > i::ConsString::kMinLength");
        // Allocate two JavaScript arrays for holding short strings.
        let one_byte_external_strings = Array::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            MAX_LENGTH + 1,
        );
        let non_one_byte_external_strings = Array::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            MAX_LENGTH + 1,
        );
        // Generate short one-byte and two-byte external strings.
        let mut i: i32 = 0;
        while i <= MAX_LENGTH {
            let one_byte = new_array::<i8>((i + 1) as usize);
            for j in 0..i {
                *one_byte.offset(j as isize).m() = b'a' as i8;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let one_byte_resource = rt::new_at(
                rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
                OneByteResource::new(one_byte, i as usize),
            );
            let one_byte_external_string = Ptr::to(&mut v8_primitive::String::new_external_one_byte(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                one_byte_resource.cast(),
            ))
            .to_local_checked();
            Ptr::to(&mut one_byte_external_strings.set(
                self.v8_context(),
                Local::from_local_integer(Integer::make(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    i,
                )),
                Local::from_local(one_byte_external_string),
            ))
            .from_just_move();
            let non_one_byte = new_array::<u16>((i + 1) as usize);
            for j in 0..i {
                *non_one_byte.offset(j as isize).m() = 0x1234;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let resource = rt::new_at(
                rt::operator_new(size_of::<Resource>()).cast::<Resource>(),
                Resource::new(non_one_byte, i as usize),
            );
            let non_one_byte_external_string = Ptr::to(&mut v8_primitive::String::new_external_two_byte(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                resource.cast(),
            ))
            .to_local_checked();
            Ptr::to(&mut non_one_byte_external_strings.set(
                self.v8_context(),
                Local::from_local_integer(Integer::make(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    i,
                )),
                Local::from_local(non_one_byte_external_string),
            ))
            .from_just_move();
            i += 1;
        }
        // Add the arrays with the short external strings in the global object.
        let global = self.v8_context().global();
        Ptr::to(&mut global.set(
            self.v8_context(),
            Local::from_local(TestWithIsolate::new_string(self, c"external_one_byte".p())),
            Local::from_local_array(one_byte_external_strings),
        ))
        .from_just_move();
        Ptr::to(&mut global.set(
            self.v8_context(),
            Local::from_local(TestWithIsolate::new_string(self, c"external_non_one_byte".p())),
            Local::from_local_array(non_one_byte_external_strings),
        ))
        .from_just_move();
        Ptr::to(&mut global.set(
            self.v8_context(),
            Local::from_local(TestWithIsolate::new_string(self, c"max_length".p())),
            Local::from_local_integer(Integer::make(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                MAX_LENGTH,
            )),
        ))
        .from_just_move();
        // Add short external one-byte and two-byte strings checking the result.
        check_eq!(
            0,
            Ptr::to(&mut TestWithIsolate::run_js(self, *TEST_BODY_SOURCE.p()).int32_value(self.v8_context()))
                .from_just_move(),
            c"0 == RunJS(source)->Int32Value(v8_context()).FromJust()"
        );
    }
}

pub static STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_external_short_string_add_test_test_info() {
    *STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalShortStringAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1056)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1056), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1056), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestExternalShortStringAddTest>(TestFactoryImpl::<StringsTestExternalShortStringAddTest>::new_strings_test_external_short_string_add_test())).0).release().cast())
    };
}

/// Make sure we cover all always-flat lengths and at least one above.
pub const MAX_LENGTH: i32 = 20;

/// Add short external one-byte and two-byte strings checking the result.
pub static TEST_BODY_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function test() {  var one_byte_chars = 'aaaaaaaaaaaaaaaaaaaa';  var non_one_byte_chars = '\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234';  if (one_byte_chars.length != max_length) return 1;  if (non_one_byte_chars.length != max_length) return 2;  var one_byte = Array(max_length + 1);  var non_one_byte = Array(max_length + 1);  for (var i = 0; i <= max_length; i++) {    one_byte[i] = one_byte_chars.substring(0, i);    non_one_byte[i] = non_one_byte_chars.substring(0, i);  };  for (var i = 0; i <= max_length; i++) {    if (one_byte[i] != external_one_byte[i]) return 3;    if (non_one_byte[i] != external_non_one_byte[i]) return 4;    for (var j = 0; j < i; j++) {      if (external_one_byte[i] !=          (external_one_byte[j] + external_one_byte[i - j])) return 5;      if (external_non_one_byte[i] !=          (external_non_one_byte[j] + external_non_one_byte[i - j])) return 6;      if (non_one_byte[i] != (non_one_byte[j] + non_one_byte[i - j])) return 7;      if (one_byte[i] != (one_byte[j] + one_byte[i - j])) return 8;      if (one_byte[i] != (external_one_byte[j] + one_byte[i - j])) return 9;      if (one_byte[i] != (one_byte[j] + external_one_byte[i - j])) return 10;      if (non_one_byte[i] !=          (external_non_one_byte[j] + non_one_byte[i - j])) return 11;      if (non_one_byte[i] !=          (non_one_byte[j] + external_non_one_byte[i - j])) return 12;    }  }  return 0;};test()".as_ptr()));

impl StringsTestExternalShortStringAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalShortStringAddTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub delete: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub set_up: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub test_body: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub setup: unsafe fn(*mut StringsTestExternalShortStringAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalShortStringAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestExternalShortStringAddTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestReplaceInvalidUtf8Test {
    pub base: TestWithContext,
}

rt::derives!(StringsTestReplaceInvalidUtf8Test, base: TestWithContext);

impl StringsTestReplaceInvalidUtf8Test {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let string = TestWithIsolate::run_js(self, c"'ab\\ud800cd'".p()).as_string();
        rt::local!(buffer, [i8; 7]);
        rt::memset_inline(buffer.cast::<rt::c_void>(), 0i32, 7usize);
        let mut size = string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer.cast(),
            7,
            WriteFlags::REPLACE_INVALID_UTF8 as i32,
            Ptr::null(),
        );
        check_eq_2!(7, size, c"7 == size");
        check_eq!(
            0,
            rt::memcmp(c"ab�cd".p().cast::<rt::c_void>(), buffer.cast::<rt::c_void>(), 7usize),
            c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\\x64\", buffer, 7)"
        );
        rt::memset_inline(buffer.cast::<rt::c_void>(), 0i32, 7usize);
        size = string.write_utf8(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            buffer.cast(),
            6,
            WriteFlags::REPLACE_INVALID_UTF8 as i32,
            Ptr::null(),
        );
        check_eq_2!(6, size, c"6 == size");
        check_eq!(
            0,
            rt::memcmp(c"ab�c".p().cast::<rt::c_void>(), buffer.cast::<rt::c_void>(), 6usize),
            c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\", buffer, 6)"
        );
    }
}

pub static STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_replace_invalid_utf8_test_test_info() {
    *STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReplaceInvalidUtf8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1163,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1163,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1163,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestReplaceInvalidUtf8Test>(
                    TestFactoryImpl::<StringsTestReplaceInvalidUtf8Test>::new_strings_test_replace_invalid_utf8_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestReplaceInvalidUtf8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestReplaceInvalidUtf8TestVtable {
    pub destroy: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub delete: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub set_up: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub tear_down: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub test_body: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub setup: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestReplaceInvalidUtf8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestReplaceInvalidUtf8TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestJSONStringifyWellFormedTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestJSONStringifyWellFormedTest, base: TestWithContext);

impl StringsTestJSONStringifyWellFormedTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = self.v8_context();
        // Test some leading surrogates (U+D800 to U+DBFF).
        // U+D800
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uD800')".p()),
            );
            0 == strcmp(c"\"\\ud800\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\ud800\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uD800')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\ud800\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DAAA
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uDAAA')".p()),
            );
            0 == strcmp(c"\"\\udaaa\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\udaaa\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDAAA')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\udaaa\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DBFF
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uDBFF')".p()),
            );
            0 == strcmp(c"\"\\udbff\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\udbff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDBFF')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\udbff\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // Test some trailing surrogates (U+DC00 to U+DFFF).
        // U+DC00
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uDC00')".p()),
            );
            0 == strcmp(c"\"\\udc00\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\udc00\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDC00')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\udc00\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DDDD
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uDDDD')".p()),
            );
            0 == strcmp(c"\"\\udddd\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\udddd\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDDDD')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\udddd\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DFFF
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                TestWithIsolate::run_js(self, c"JSON.stringify('\\uDFFF')".p()),
            );
            0 == strcmp(c"\"\\udfff\"".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"\\\"\\\\udfff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDFFF')\")))");
        let json = TestWithIsolate::new_string(self, c"\"\\udfff\"".p());
        let parsed =
            Ptr::to(&mut JSON::parse(context, json, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
        check!(
            Ptr::to(
                &mut Ptr::to(&mut JSON::stringify(context, parsed, Local::new()))
                    .to_local_checked()
                    .equals(context, Local::from_local(json))
            )
            .from_just_move(),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
    }
}

pub static STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_json_stringify_well_formed_test_test_info() {
    *STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSONStringifyWellFormed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1180)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1180), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestJSONStringifyWellFormedTest>(TestFactoryImpl::<StringsTestJSONStringifyWellFormedTest>::new_strings_test_json_stringify_well_formed_test())).0).release().cast())
    };
}

impl StringsTestJSONStringifyWellFormedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestJSONStringifyWellFormedTestVtable {
    pub destroy: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub delete: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub set_up: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub tear_down: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub test_body: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub setup: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestJSONStringifyWellFormedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestJSONStringifyWellFormedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCachedHashOverflowTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestCachedHashOverflowTest, base: TestWithContext);

impl StringsTestCachedHashOverflowTest {
    pub unsafe fn test_body(&self) {
        // We incorrectly allowed strings to be tagged as array indices even if their
        // values didn't fit in the hash field.
        // See http://code.google.com/p/v8/issues/detail?id=728
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Lines must be executed sequentially. Combining them into one script
        // makes the bug go away.
        let mut lines: [Ptr<i8>; 7] = [
            c"var x = [];".p(),
            c"x[4] = 42;".p(),
            c"var s = \"1073741828\";".p(),
            c"x[s];".p(),
            c"x[s] = 37;".p(),
            c"x[4];".p(),
            c"x[s];".p(),
        ];
        let fortytwo = Handle::<Smi>::with_object_smi(Smi::from_int(42), isolate);
        let thirtyseven = Handle::<Smi>::with_object_smi(Smi::from_int(37), isolate);
        let mut results: [Handle<Object>; 7] = [
            Handle::<Object>::from_handle(isolate.factory().undefined_value()),
            Handle::<Object>::from_handle_smi(fortytwo),
            Handle::<Object>::from_handle(isolate.factory().undefined_value()),
            Handle::<Object>::from_handle(isolate.factory().undefined_value()),
            Handle::<Object>::from_handle_smi(thirtyseven),
            Handle::<Object>::from_handle_smi(fortytwo),
            Handle::<Object>::from_handle_smi(/* Bug yielded 42 here. */ thirtyseven),
        ];
        let context = self.v8_context();
        let mut i: usize = 0;
        while i < arraysize!(lines) {
            let line = *lines.p().cast::<Ptr<i8>>().add(i);
            rt::printf(c"%s\n".p(), rt::va!(line));
            let result = Ptr::to(
                &mut Ptr::to(&mut Script::compile(
                    context,
                    Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                        line,
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked(),
                    Ptr::null(),
                ))
                .to_local_checked()
                .run(context),
            )
            .to_local_checked();
            check_eq!(
                is_undefined_object((*results.p().cast::<Handle<Object>>().add(i)).deref_object()),
                result.is_undefined(),
                c"IsUndefined(*results[i]) == result->IsUndefined()"
            );
            check_eq!(
                is_number((*results.p().cast::<Handle<Object>>().add(i)).deref_object()),
                result.is_number(),
                c"IsNumber(*results[i]) == result->IsNumber()"
            );
            if result.is_number() {
                let mut value: i32 = 0;
                check!(
                    Object::to_int32_object((*results.p().cast::<Handle<Object>>().add(i)).deref_object(), value.p()),
                    c"Object::ToInt32(*results[i], &value)"
                );
                check_eq!(
                    value,
                    Ptr::to(&mut result.to_int32(context)).to_local_checked().value(),
                    c"value == result->ToInt32(context).ToLocalChecked()->Value()"
                );
            }
            i += 1;
        }
    }
}

pub static STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_cached_hash_overflow_test_test_info() {
    *STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CachedHashOverflow".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1265,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1265,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1265,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestCachedHashOverflowTest>(
                    TestFactoryImpl::<StringsTestCachedHashOverflowTest>::new_strings_test_cached_hash_overflow_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestCachedHashOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCachedHashOverflowTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub delete: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub set_up: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub tear_down: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub test_body: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub setup: unsafe fn(*mut StringsTestCachedHashOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCachedHashOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestCachedHashOverflowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromConsTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestSliceFromConsTest, base: TestWithContext);

impl StringsTestSliceFromConsTest {
    pub unsafe fn test_body(&self) {
        if !FlagValues::STRING_SLICES.to_value() {
            return;
        }
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let string = factory
            .new_string_from_static_chars::<19>(Ptr::new(rt::literal(b"parentparentparent\0")), AllocationType::Young);
        let parent = factory.new_cons_string_left_handle(string, string, AllocationType::Young).to_handle_checked();
        check!(is_cons_string(parent.deref().base), c"IsConsString(*parent)");
        check!(!parent.is_flat(), c"!parent->IsFlat()");
        let slice = <DirectHandle<String>>::from_handle(factory.new_sub_string_handle(parent, 1, 25));
        // After slicing, the original string becomes a flat cons.
        check!(parent.is_flat(), c"parent->IsFlat()");
        check!(is_sliced_string_heap_object(slice.deref().base), c"IsSlicedString(*slice)");
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        // Parent could have been short-circuited.
        let _cmp = cmp_eq_impl_tagged_tagged::<_, String>(
            cast::<SlicedString, String, _, Tagged<SlicedString>>(slice.deref()).parent(),
            if is_cons_string(parent.deref().base) {
                cast::<ConsString, String, _, Tagged<ConsString>>(parent.deref()).first()
            } else {
                parent.deref()
            },
        );
        rt::check!(_cmp, v8_fatal, c"Cast<SlicedString>(*slice)->parent() == IsConsString(*parent) ? Tagged(Cast<ConsString>(*parent)->first()) : *parent");
        check!(
            is_seq_string_heap_object(
                cast::<SlicedString, String, _, Tagged<SlicedString>>(slice.deref()).parent().base
            ),
            c"IsSeqString(Cast<SlicedString>(*slice)->parent())"
        );
        check!(slice.is_flat(), c"slice->IsFlat()");
    }
}

pub static STRINGS_TEST_SLICE_FROM_CONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_cons_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_CONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SliceFromCons".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1311,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1311,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1311,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestSliceFromConsTest>(
                    TestFactoryImpl::<StringsTestSliceFromConsTest>::new_strings_test_slice_from_cons_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestSliceFromConsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_SLICE_FROM_CONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromConsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromConsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_CONS_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestSliceFromConsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestSliceFromConsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource {
    pub base: ExternalOneByteStringResource,
    pub data: Vector<i8>,
}

rt::derives!(OneByteVectorResource, base: ExternalOneByteStringResource);

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: Vector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: vector };
        this.vptr = Ptr::new(rt::table!(ONE_BYTE_VECTOR_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.length() as usize }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data.begin() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResourceVtable {
    pub destroy: unsafe fn(*mut OneByteVectorResource),
    pub delete: unsafe fn(*mut OneByteVectorResource),
    pub is_cacheable: unsafe fn(*const OneByteVectorResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteVectorResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteVectorResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteVectorResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteVectorResource),
    pub lock: unsafe fn(*const OneByteVectorResource),
    pub unlock: unsafe fn(*const OneByteVectorResource),
    pub data: unsafe fn(*const OneByteVectorResource) -> *const i8,
    pub length: unsafe fn(*const OneByteVectorResource) -> usize,
}

pub static ONE_BYTE_VECTOR_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteVectorResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OneByteVectorResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalTest, base: TestWithContext);

impl StringsTestInternalizeExternalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            stress_incremental_marking =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_incremental_marking.p(), false)
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()).cast::<OneByteVectorResource>(),
            OneByteVectorResource::new(Vector::with_data(c"prop-1234".p(), 9)),
        );
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                TestWithPlatform,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let ext_string = Ptr::to(&mut v8_primitive::String::new_external_one_byte(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                resource.cast(),
            ))
            .to_local_checked();
            let string = Utils::open_handle_ptr(ext_string.deref());
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
            check!(
                !HeapLayout::in_young_generation_heap_object(string.deref().base),
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
            isolate.string_table();
            let _cmp = StringTable::try_string_to_index_or_lookup_existing(isolate, string.ptr())
                == Smi::from_int(NOT_FOUND).ptr();
            rt::check!(_cmp, v8_fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            factory.internalize_name_string(string);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
            check!(
                !HeapLayout::in_young_generation_heap_object(string.deref().base),
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InternalizeExternal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1347,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1347,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1347,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalTest>(
                    TestFactoryImpl::<StringsTestInternalizeExternalTest>::new_strings_test_internalize_external_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestInternalizeExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress1402187Test {
    pub base: TestWithContext,
}

rt::derives!(StringsTestRegress1402187Test, base: TestWithContext);

impl StringsTestRegress1402187Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()).cast::<OneByteVectorResource>(),
            OneByteVectorResource::new(Vector::with_data(EXT_STRING_CONTENT.p().cast(), 19)),
        );
        let fake_hash = Name::create_hash_field_value(4711, HashFieldType::Hash);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                TestWithPlatform,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            // Internalize a string with the same hash to ensure collision.
            let intern = factory.new_string_from_ascii_checked(c"internalized1234567".p(), AllocationType::Old);
            intern.set_raw_hash_field(fake_hash);
            factory.internalize_name_string(intern);
            check!(is_internalized_string_heap_object(intern.deref().base), c"IsInternalizedString(*intern)");
            let ext_string = Utils::to_local::<String, _, v8_primitive::String>(
                factory.new_string_from_ascii_checked(EXT_STRING_CONTENT.p().cast(), AllocationType::Old),
            );
            check!(
                ext_string.make_external_isolate_external_one_byte_string_resource(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    resource.cast()
                ),
                c"ext_string->MakeExternal(v8_isolate(), resource)"
            );
            let mut string = Utils::open_handle_ptr(ext_string.deref());
            string.set_raw_hash_field(fake_hash);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(
                !StringShape::new(string.deref()).is_uncached_external(),
                c"!StringShape(*string).IsUncachedExternal()"
            );
            check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
            check!(
                !String::equals_isolate(isolate, DirectHandle::from_handle(string), DirectHandle::from_handle(intern)),
                c"!String::Equals(isolate, string, intern)"
            );
            check_eq!(string.hash(), intern.hash(), c"string->hash() == intern->hash()");
            check_eq!(string.length(), intern.length(), c"string->length() == intern->length()");
            isolate.string_table();
            let _cmp = StringTable::try_string_to_index_or_lookup_existing(isolate, string.ptr())
                == Smi::from_int(NOT_FOUND).ptr();
            rt::check!(_cmp, v8_fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            string = factory.internalize_string_string(string);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
    }
}

pub static STRINGS_TEST_REGRESS1402187_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_regress1402187_test_test_info() {
    *STRINGS_TEST_REGRESS1402187_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress1402187".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1376,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1376,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1376,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestRegress1402187Test>(
                    TestFactoryImpl::<StringsTestRegress1402187Test>::new_strings_test_regress1402187_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// This won't leak; the external string mechanism will call Dispose() on it.
pub static EXT_STRING_CONTENT: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"prop-1234567890asdf"));

impl StringsTestRegress1402187Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_REGRESS1402187_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress1402187TestVtable {
    pub destroy: unsafe fn(*mut StringsTestRegress1402187Test),
    pub delete: unsafe fn(*mut StringsTestRegress1402187Test),
    pub set_up: unsafe fn(*mut StringsTestRegress1402187Test),
    pub tear_down: unsafe fn(*mut StringsTestRegress1402187Test),
    pub test_body: unsafe fn(*mut StringsTestRegress1402187Test),
    pub setup: unsafe fn(*mut StringsTestRegress1402187Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REGRESS1402187_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestRegress1402187TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestRegress1402187TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromExternalTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestSliceFromExternalTest, base: TestWithContext);

impl StringsTestSliceFromExternalTest {
    pub unsafe fn test_body(&self) {
        if !FlagValues::STRING_SLICES.to_value() {
            return;
        }
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let mut resource = OneByteVectorResource::new(Vector::with_data(c"abcdefghijklmnopqrstuvwxyz".p(), 26));
        let string = factory.new_external_string_from_one_byte(resource.p().cast()).to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        let slice = <DirectHandle<String>>::from_handle(factory.new_sub_string_handle(string, 1, 25));
        check!(is_sliced_string_heap_object(slice.deref().base), c"IsSlicedString(*slice)");
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        let _cmp = cmp_eq_impl_tagged_tagged(
            cast::<SlicedString, String, _, Tagged<SlicedString>>(slice.deref()).parent(),
            string.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<SlicedString>(*slice)->parent() == *string");
        check!(
            is_external_string_heap_object(
                cast::<SlicedString, String, _, Tagged<SlicedString>>(slice.deref()).parent().base
            ),
            c"IsExternalString(Cast<SlicedString>(*slice)->parent())"
        );
        check!(slice.is_flat(), c"slice->IsFlat()");
        // This avoids the GC from trying to free stack allocated resources.
        cast::<ExternalString, String, _, Handle_2<ExternalString>>(string)
            .release_resource_for_testing(TestWithIsolate::i_isolate(self));
    }
}

pub static STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_external_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SliceFromExternal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1419,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1419,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1419,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestSliceFromExternalTest>(
                    TestFactoryImpl::<StringsTestSliceFromExternalTest>::new_strings_test_slice_from_external_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestSliceFromExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromExternalTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestSliceFromExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestSliceFromExternalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn externalize_during_json_stringify_callback(args: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = args.get_isolate();
    let context = isolate.get_current_context();
    let key = Ptr::to(
        &mut Ptr::to(&mut Script::compile(
            context,
            v8_primitive::String::new_from_utf8_literal_with_type::<2, 2>(
                isolate,
                Ptr::new(rt::literal(b"p\0")),
                NewStringType::Normal,
            ),
            Ptr::null(),
        ))
        .to_local_checked()
        .run(context),
    )
    .to_local_checked();
    let resource = rt::new_at(
        rt::operator_new(size_of::<OneByteVectorResource>()).cast::<OneByteVectorResource>(),
        OneByteVectorResource::new(Vector::with_data(
            EXTERNALIZE_DURING_JSON_STRINGIFY_CALLBACK_EXT_STRING_CONTENT.p().cast(),
            19,
        )),
    );
    check!(
        v8_primitive::String::cast(key.deref().cast())
            .make_external_isolate_external_one_byte_string_resource(isolate, resource.cast()),
        c"v8::String::Cast(*key)->MakeExternal(isolate, resource)"
    );
}

pub unsafe fn externalize_during_json_stringify_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    externalize_during_json_stringify_callback(Ptr::new(p0))
}

pub static EXTERNALIZE_DURING_JSON_STRINGIFY_CALLBACK_EXT_STRING_CONTENT: rt::Const<[i8; 20]> =
    rt::Const::new(rt::chars(b"prop-1234567890asdf"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalizeDuringJsonStringifyTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestExternalizeDuringJsonStringifyTest, base: TestWithContext);

impl StringsTestExternalizeDuringJsonStringifyTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global = ObjectTemplate::make(isolate, Local::new());
        global.set_isolate(
            isolate,
            c"callExternal".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(externalize_during_json_stringify_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let local_context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(local_context));
        let stringified = TestWithIsolate::run_js_context(self, local_context, TEST_BODY_SCRIPT.p().cast());
        check!(Ptr::to(&mut v8_primitive::String::new_from_utf8_literal_with_type::<59, 59>(isolate, Ptr::new(rt::literal(b"[{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}]\0")), NewStringType::Normal).equals(local_context, stringified)).from_just_move(), c"v8::String::NewFromUtf8Literal( isolate, R\"([{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}])\") ->Equals(local_context, stringified) .FromJust()");
    }
}

pub static STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_externalize_during_json_stringify_test_test_info() {
    *STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalizeDuringJsonStringify".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1454)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1454), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestExternalizeDuringJsonStringifyTest>(TestFactoryImpl::<StringsTestExternalizeDuringJsonStringifyTest>::new_strings_test_externalize_during_json_stringify_test())).0).release().cast())
    };
}

pub static TEST_BODY_SCRIPT: rt::Const<[i8; 136]> = rt::Const::new(rt::chars(b"\n    var p = \"prop-1234567890asdf\";\n    JSON.stringify([\n      { [p]: 3 },\n      { toJSON: callExternal },\n      { [p]: 4 },\n    ]);\n  "));

impl StringsTestExternalizeDuringJsonStringifyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalizeDuringJsonStringifyTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub delete: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub set_up: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub test_body: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub setup: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalizeDuringJsonStringifyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestExternalizeDuringJsonStringifyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTrivialSliceTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestTrivialSliceTest, base: TestWithContext);

impl StringsTestTrivialSliceTest {
    pub unsafe fn test_body(&self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::STRING_SLICES.to_value() {
            return;
        }
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let init = c"var str = 'abcdefghijklmnopqrstuvwxyz';".p();
        let check = c"str.slice(0,26)".p();
        let crosscheck = c"str.slice(1,25)".p();
        TestWithIsolate::run_js(self, init);
        let mut result = TestWithIsolate::run_js(self, check);
        check!(result.is_string(), c"result->IsString()");
        let mut string = Utils::open_handle_ptr(v8_primitive::String::cast(result.deref().cast()));
        check!(!is_sliced_string_heap_object(string.deref().base), c"!IsSlicedString(*string)");
        string = factory.new_sub_string_handle(string, 0, 26);
        check!(!is_sliced_string_heap_object(string.deref().base), c"!IsSlicedString(*string)");
        result = TestWithIsolate::run_js(self, crosscheck);
        check!(result.is_string(), c"result->IsString()");
        string = Utils::open_handle_ptr(v8_primitive::String::cast(result.deref().cast()));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check_eq!(
            0,
            strcmp(c"bcdefghijklmnopqrstuvwxy".as_ptr(), rt::scoped(string.to_c_string(Ptr::null())).0.get().raw()),
            c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())"
        );
    }
}

pub static STRINGS_TEST_TRIVIAL_SLICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_trivial_slice_test_test_info() {
    *STRINGS_TEST_TRIVIAL_SLICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrivialSlice".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1480,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1480,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1480,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestTrivialSliceTest>(
                    TestFactoryImpl::<StringsTestTrivialSliceTest>::new_strings_test_trivial_slice_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestTrivialSliceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_TRIVIAL_SLICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTrivialSliceTestVtable {
    pub destroy: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub delete: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub set_up: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub tear_down: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub test_body: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub setup: unsafe fn(*mut StringsTestTrivialSliceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_TRIVIAL_SLICE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestTrivialSliceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestTrivialSliceTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromSliceTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestSliceFromSliceTest, base: TestWithContext);

impl StringsTestSliceFromSliceTest {
    pub unsafe fn test_body(&self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::STRING_SLICES.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let init = c"var str = 'abcdefghijklmnopqrstuvwxyz';".p();
        let slice = c"var slice = ''; slice = str.slice(1,-1); slice".p();
        let slice_from_slice = c"slice.slice(1,-1);".p();
        TestWithIsolate::run_js(self, init);
        let mut result = TestWithIsolate::run_js(self, slice);
        check!(result.is_string(), c"result->IsString()");
        let mut string = Utils::open_direct_handle_string(v8_primitive::String::cast(result.deref().cast()));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check!(
            is_seq_string_heap_object(
                cast::<SlicedString, String, _, Tagged<SlicedString>>(string.deref()).parent().base
            ),
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        check_eq!(
            0,
            strcmp(c"bcdefghijklmnopqrstuvwxy".as_ptr(), rt::scoped(string.to_c_string(Ptr::null())).0.get().raw()),
            c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())"
        );
        result = TestWithIsolate::run_js(self, slice_from_slice);
        check!(result.is_string(), c"result->IsString()");
        string = Utils::open_direct_handle_string(v8_primitive::String::cast(result.deref().cast()));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check!(
            is_seq_string_heap_object(
                cast::<SlicedString, String, _, Tagged<SlicedString>>(string.deref()).parent().base
            ),
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        check_eq!(
            0,
            strcmp(c"cdefghijklmnopqrstuvwx".as_ptr(), rt::scoped(string.to_c_string(Ptr::null())).0.get().raw()),
            c"0 == strcmp(\"cdefghijklmnopqrstuvwx\", string->ToCString().get())"
        );
    }
}

pub static STRINGS_TEST_SLICE_FROM_SLICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_slice_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_SLICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SliceFromSlice".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1508,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1508,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1508,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestSliceFromSliceTest>(
                    TestFactoryImpl::<StringsTestSliceFromSliceTest>::new_strings_test_slice_from_slice_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestSliceFromSliceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_SLICE_FROM_SLICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromSliceTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromSliceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_SLICE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestSliceFromSliceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestSliceFromSliceTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestOneByteArrayJoinTest {
    pub base: TestWithPlatform,
}

rt::derives!(StringsUninitializedTestOneByteArrayJoinTest, base: TestWithPlatform);

impl StringsUninitializedTestOneByteArrayJoinTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        // Set heap limits.
        create_params.constraints.set_max_young_generation_size_in_bytes((3 * MB) as usize);
        create_params.constraints.set_max_old_generation_size_in_bytes((7 * MB) as usize);
        create_params.m().array_buffer_allocator = allocator.get();
        let isolate = Isolate::make(create_params);
        isolate.enter();
        {
            // String s is made of 2^17 = 131072 'c' characters and a is an array
            // starting with 'bad', followed by 2^14 times the string s. That means the
            // total length of the concatenated strings is 2^31 + 3. So on 32bit systems
            // summing the lengths of the strings (as Smis) overflows and wraps.
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(isolate));
            check!(try_run_js(isolate, context, c"var two_14 = Math.pow(2, 14);var two_17 = Math.pow(2, 17);var s = Array(two_17 + 1).join('c');var a = ['bad'];for (var i = 1; i <= two_14; i++) a.push(s);a.join();".p()).is_empty(), c"TryRunJS(isolate, context, \"var two_14 = Math.pow(2, 14);\" \"var two_17 = Math.pow(2, 17);\" \"var s = Array(two_17 + 1).join('c');\" \"var a = ['bad'];\" \"for (var i = 1; i <= two_14; i++) a.push(s);\" \"a.join(\" \");\") .IsEmpty()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        isolate.exit();
        isolate.dispose();
    }
}

pub static STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_uninitialized_test_one_byte_array_join_test_test_info() {
    *STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneByteArrayJoin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1535)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1535), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsUninitializedTestOneByteArrayJoinTest>(TestFactoryImpl::<StringsUninitializedTestOneByteArrayJoinTest>::new_strings_uninitialized_test_one_byte_array_join_test())).0).release().cast())
    };
}

impl StringsUninitializedTestOneByteArrayJoinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestOneByteArrayJoinTestVtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub delete: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub set_up: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub tear_down: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub test_body: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub setup: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsUninitializedTestOneByteArrayJoinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsUninitializedTestOneByteArrayJoinTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static GLOBAL_USE_COUNTS: rt::Global<Ptr<i32>> = rt::Global::new(Ptr::null());

pub unsafe fn mock_use_counter_callback(isolate: Ptr<Isolate>, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p.m() = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(Ptr::new(p0), UseCounterFeature::from_raw(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCountBreakIteratorTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestCountBreakIteratorTest, base: TestWithContext);

impl StringsTestCountBreakIteratorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p().m() = use_counts.p().cast();
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .set_use_counter_callback(Some(mock_use_counter_callback_plain));
        check_eq!(
            0,
            use_counts[UseCounterFeature::BreakIterator as usize],
            c"0 == use_counts[v8::Isolate::kBreakIterator]"
        );
        let result = TestWithIsolate::run_js(self, c"(function() {  if (!this.Intl) return 0;  var iterator = Intl.v8BreakIterator(['en']);  iterator.adoptText('Now is the time');  iterator.next();  return iterator.next();})();".p());
        check!(result.is_number(), c"result->IsNumber()");
        let uses: i32 =
            if Ptr::to(&mut result.to_int32(self.v8_context())).to_local_checked().value() == 0 { 0 } else { 1 };
        check_eq!(
            uses,
            use_counts[UseCounterFeature::BreakIterator as usize],
            c"uses == use_counts[v8::Isolate::kBreakIterator]"
        );
        // Make sure GC cleans up the break iterator, so we don't get a memory leak
        // reported by ASAN.
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .low_memory_notification();
        *GLOBAL_USE_COUNTS.p().m() = Ptr::null();
    }
}

pub static STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_count_break_iterator_test_test_info() {
    *STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountBreakIterator".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1584,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1584,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1584,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestCountBreakIteratorTest>(
                    TestFactoryImpl::<StringsTestCountBreakIteratorTest>::new_strings_test_count_break_iterator_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestCountBreakIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCountBreakIteratorTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub delete: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub set_up: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub tear_down: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub test_body: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub setup: unsafe fn(*mut StringsTestCountBreakIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCountBreakIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestCountBreakIteratorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringReplaceAtomTwoByteResultTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringReplaceAtomTwoByteResultTest, base: TestWithContext);

impl StringsTestStringReplaceAtomTwoByteResultTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let result = TestWithIsolate::run_js(self, c"var subject = 'one_byte~only~string~'; var replace = '\x80';            subject.replace(/~/g, replace);  ".p());
        check!(result.is_string(), c"result->IsString()");
        let string = Utils::open_direct_handle_string(v8_primitive::String::cast(result.deref().cast()));
        check!(string.is_two_byte_representation(), c"string->IsTwoByteRepresentation()");
        let expected = TestWithIsolate::new_string(self, c"one_byte\x80only\x80string\x80".p());
        check!(
            Ptr::to(&mut expected.equals(self.v8_context(), result)).from_just_move(),
            c"expected->Equals(v8_context(), result).FromJust()"
        );
    }
}

pub static STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_string_replace_atom_two_byte_result_test_test_info() {
    *STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringReplaceAtomTwoByteResult".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1608)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1608), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1608), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringReplaceAtomTwoByteResultTest>(TestFactoryImpl::<StringsTestStringReplaceAtomTwoByteResultTest>::new_strings_test_string_replace_atom_two_byte_result_test())).0).release().cast())
    };
}

impl StringsTestStringReplaceAtomTwoByteResultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringReplaceAtomTwoByteResultTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub delete: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub set_up: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub tear_down: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub test_body: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub setup: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringReplaceAtomTwoByteResultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestStringReplaceAtomTwoByteResultTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestLineEndsTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestLineEndsTest, base: TestWithContext);

impl StringsTestLineEndsTest {
    pub unsafe fn test_body(&self) {
        // The search takes 16 bytes at a time. Compare it with one that takes one
        // character at a time.
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        rt::local!(rng = MyRandomNumberGenerator::construct());
        // The second half of the characters needs two bytes.
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = true;
        *t.p().cast::<bool>().add(1).m() = false;
        let range = initializer_list::<bool>::of(t.p().raw());
        for one_byte in rt::values(range.begin(), range.end()) {
            let mut t_2 = rt::room!([f64; 3]);
            *t_2.p().cast::<f64>().m() = 0.02;
            *t_2.p().cast::<f64>().add(1).m() = 0.2;
            *t_2.p().cast::<f64>().add(2).m() = 0.9;
            let range_2 = initializer_list::<f64>::of(t_2.p().raw());
            for density in rt::values(range_2.begin(), range_2.end()) {
                let mut length: i32 = 0;
                while length < 80 {
                    {
                        rt::scoped!(vector<u16, allocator<u16>>, characters = vector::<u16, allocator<u16>>::new());
                        for _ in 0..length {
                            characters.push_back_copy(if rng.next_with_threshold(density) {
                                *TEST_BODY_TERMINATORS.p().cast::<u16>().offset(rng.next_with_max(if one_byte {
                                    2
                                } else {
                                    4
                                })
                                    as isize)
                            } else {
                                *TEST_BODY_OTHERS.p().cast::<u16>().offset(rng.next_with_max(if one_byte {
                                    4
                                } else {
                                    8
                                }) as isize)
                            });
                        }
                        rt::scoped!(vector<i32, allocator<i32>>, expected = vector::<i32, allocator<i32>>::new());
                        let mut i: i32 = 0;
                        while i < length {
                            let before_newline = i.wrapping_add(1) < length
                                && *characters.index_mut(i.wrapping_add(1) as usize) == b'\n' as u16;
                            if *characters.index_mut(i as usize) == b'\n' as u16
                                || (*characters.index_mut(i as usize) == 13 && !before_newline)
                                || *characters.index_mut(i as usize) == 0x2028
                                || *characters.index_mut(i as usize) == 0x2029
                            {
                                expected.push_back_copy(i);
                            }
                            i = i.wrapping_add(1);
                        }
                        expected.push_back_copy(length);
                        // This makes a one-byte string if all of the characters fit.
                        let string = <DirectHandle<String>>::from_handle(
                            TestWithIsolate::i_isolate(self)
                                .factory()
                                .new_string_from_two_byte(vector_of(characters.p()).to_vector(), AllocationType::Young)
                                .to_handle_checked(),
                        );
                        rt::object!(SmallVector<i32, 32>, line_ends = String::calculate_line_ends_vector_isolate(TestWithIsolate::i_isolate(self), string, true));
                        check_eq!(expected.size(), line_ends.size(), c"expected.size() == line_ends.size()");
                        for i in 0..expected.size() {
                            check_eq!(*expected.index_mut(i), *line_ends.index_mut(i), c"expected[i] == line_ends[i]");
                        }
                    }
                    length = length.wrapping_add(1);
                }
            }
        }
    }
}

pub static STRINGS_TEST_LINE_ENDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_line_ends_test_test_info() {
    *STRINGS_TEST_LINE_ENDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LineEnds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1623,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1623,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1623,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestLineEndsTest>(TestFactoryImpl::<
                    StringsTestLineEndsTest,
                >::new_strings_test_line_ends_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// The second half of the characters needs two bytes.
pub static TEST_BODY_TERMINATORS: rt::Const<[u16; 4]> = rt::Const::new([b'\n' as u16, 13, 0x2028, 0x2029]);

pub static TEST_BODY_OTHERS: rt::Const<[u16; 8]> =
    rt::Const::new([b'a' as u16, 0x0B, 0x28, 0x29, 0x0A0D, 0x2027, 0x202A, 0x280A]);

impl StringsTestLineEndsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_LINE_ENDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestLineEndsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestLineEndsTest),
    pub delete: unsafe fn(*mut StringsTestLineEndsTest),
    pub set_up: unsafe fn(*mut StringsTestLineEndsTest),
    pub tear_down: unsafe fn(*mut StringsTestLineEndsTest),
    pub test_body: unsafe fn(*mut StringsTestLineEndsTest),
    pub setup: unsafe fn(*mut StringsTestLineEndsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_LINE_ENDS_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestLineEndsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestLineEndsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestIsAsciiTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestIsAsciiTest, base: TestWithContext);

impl StringsTestIsAsciiTest {
    pub unsafe fn test_body(&self) {
        check!(String::is_ascii(Ptr::null(), 0), c"String::IsAscii(static_cast<char*>(nullptr), 0)");
        check!(String::is_one_byte(Ptr::null(), 0), c"String::IsOneByte(static_cast<base::uc16*>(nullptr), 0)");
    }
}

pub static STRINGS_TEST_IS_ASCII_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_is_ascii_test_test_info() {
    *STRINGS_TEST_IS_ASCII_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsAscii".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1670,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1670,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1670,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestIsAsciiTest>(TestFactoryImpl::<
                    StringsTestIsAsciiTest,
                >::new_strings_test_is_ascii_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestIsAsciiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_IS_ASCII_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestIsAsciiTestVtable {
    pub destroy: unsafe fn(*mut StringsTestIsAsciiTest),
    pub delete: unsafe fn(*mut StringsTestIsAsciiTest),
    pub set_up: unsafe fn(*mut StringsTestIsAsciiTest),
    pub tear_down: unsafe fn(*mut StringsTestIsAsciiTest),
    pub test_body: unsafe fn(*mut StringsTestIsAsciiTest),
    pub setup: unsafe fn(*mut StringsTestIsAsciiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_IS_ASCII_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestIsAsciiTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestIsAsciiTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResource {
    pub base: ExternalStringResource,
}

rt::derives!(DummyResource, base: ExternalStringResource);

impl DummyResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResource::new() };
        this.vptr = Ptr::new(rt::table!(DUMMY_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalStringResource::destroy(self); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { Ptr::null() }

    #[inline]
    pub unsafe fn length(&self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResourceVtable {
    pub destroy: unsafe fn(*mut DummyResource),
    pub delete: unsafe fn(*mut DummyResource),
    pub is_cacheable: unsafe fn(*const DummyResource) -> bool,
    pub unaccount: unsafe fn(*mut DummyResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const DummyResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const DummyResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut DummyResource),
    pub lock: unsafe fn(*const DummyResource),
    pub unlock: unsafe fn(*const DummyResource),
    pub data: unsafe fn(*const DummyResource) -> *const u16,
    pub length: unsafe fn(*const DummyResource) -> usize,
}

pub static DUMMY_RESOURCE_VTABLE: rt::Const<(rt::VTable<DummyResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DummyResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResource {
    pub base: ExternalOneByteStringResource,
}

rt::derives!(DummyOneByteResource, base: ExternalOneByteStringResource);

impl DummyOneByteResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.vptr = Ptr::new(rt::table!(DUMMY_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { Ptr::null() }

    #[inline]
    pub unsafe fn length(&self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResourceVtable {
    pub destroy: unsafe fn(*mut DummyOneByteResource),
    pub delete: unsafe fn(*mut DummyOneByteResource),
    pub is_cacheable: unsafe fn(*const DummyOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut DummyOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const DummyOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const DummyOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut DummyOneByteResource),
    pub lock: unsafe fn(*const DummyOneByteResource),
    pub unlock: unsafe fn(*const DummyOneByteResource),
    pub data: unsafe fn(*const DummyOneByteResource) -> *const i8,
    pub length: unsafe fn(*const DummyOneByteResource) -> usize,
}

pub static DUMMY_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<DummyOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DummyOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInvalidExternalStringTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInvalidExternalStringTest, base: TestWithContext);

impl StringsTestInvalidExternalStringTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let mut r = DummyOneByteResource::new();
            check!(
                isolate.factory().new_external_string_from_one_byte(r.p().cast()).is_null(),
                c"isolate->factory()->NewExternalStringFromOneByte(&r).is_null()"
            );
            check!(isolate.has_exception(), c"isolate->has_exception()");
            isolate.clear_exception();
        }
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let mut r = DummyResource::new();
        check!(
            isolate.factory().new_external_string_from_two_byte(r.p().cast()).is_null(),
            c"isolate->factory()->NewExternalStringFromTwoByte(&r).is_null()"
        );
        check!(isolate.has_exception(), c"isolate->has_exception()");
        isolate.clear_exception();
    }
}

pub static STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_invalid_external_string_test_test_info() {
    *STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidExternalString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1756)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1756), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1756), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInvalidExternalStringTest>(TestFactoryImpl::<StringsTestInvalidExternalStringTest>::new_strings_test_invalid_external_string_test())).0).release().cast())
    };
}

impl StringsTestInvalidExternalStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInvalidExternalStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub delete: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub set_up: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub tear_down: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub test_body: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub setup: unsafe fn(*mut StringsTestInvalidExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInvalidExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInvalidExternalStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromUtf8Test {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringOOMNewStringFromUtf8Test, base: TestWithContext);

impl StringsTestStringOOMNewStringFromUtf8Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(mut dummy = UniqueArray::<i8>::new_for_overwrite(TEST_BODY_INVALID as usize));
        rt::memset(dummy.begin().cast::<rt::c_void>(), 0i32, dummy.size() * size_of::<i8>());
        rt::check!(
            isolate
                .factory()
                .new_string_from_utf8(string_view::with_value(dummy.begin(), dummy.size()), AllocationType::Young)
                .is_null(),
            v8_fatal,
            c"isolate->factory()->NewStringFromUtf8({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(dummy.begin().cast::<rt::c_void>(), 0x20i32, dummy.size() * size_of::<i8>());
        rt::check!(isolate.has_exception(), v8_fatal, c"isolate->has_exception()");
        isolate.clear_exception();
    }
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_oom_new_string_from_utf8_test_test_info() {
    *STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringOOMNewStringFromUtf8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1789)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1789), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1789), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringOOMNewStringFromUtf8Test>(TestFactoryImpl::<StringsTestStringOOMNewStringFromUtf8Test>::new_strings_test_string_oom_new_string_from_utf8_test())).0).release().cast())
    };
}

pub const TEST_BODY_INVALID: i32 = (String::MAX_LENGTH + 1) as i32;

impl StringsTestStringOOMNewStringFromUtf8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromUtf8TestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub delete: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub set_up: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub tear_down: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub test_body: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub setup: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringOOMNewStringFromUtf8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestStringOOMNewStringFromUtf8TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromOneByteTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringOOMNewStringFromOneByteTest, base: TestWithContext);

impl StringsTestStringOOMNewStringFromOneByteTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(mut dummy = UniqueArray::<u8>::new_for_overwrite(STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_BODY_INVALID as usize));
        rt::memset(dummy.begin().cast::<rt::c_void>(), 0i32, dummy.size() * size_of::<u8>());
        rt::check!(
            isolate
                .factory()
                .new_string_from_one_byte(Vector::with_data(dummy.begin(), dummy.size()), AllocationType::Young)
                .is_null(),
            v8_fatal,
            c"isolate->factory()->NewStringFromOneByte({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(dummy.begin().cast::<rt::c_void>(), 0x20i32, dummy.size() * size_of::<u8>());
        rt::check!(isolate.has_exception(), v8_fatal, c"isolate->has_exception()");
        isolate.clear_exception();
    }
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_string_oom_new_string_from_one_byte_test_test_info() {
    *STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringOOMNewStringFromOneByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1790)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1790), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1790), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringOOMNewStringFromOneByteTest>(TestFactoryImpl::<StringsTestStringOOMNewStringFromOneByteTest>::new_strings_test_string_oom_new_string_from_one_byte_test())).0).release().cast())
    };
}

pub const STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_BODY_INVALID: i32 =
    (String::MAX_LENGTH + 1) as i32;

impl StringsTestStringOOMNewStringFromOneByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromOneByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub delete: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub set_up: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub tear_down: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub test_body: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub setup: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringOOMNewStringFromOneByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestStringOOMNewStringFromOneByteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestFormatMessageTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestFormatMessageTest, base: TestWithContext);

impl StringsTestFormatMessageTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let arg0 = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"arg0".p(), AllocationType::Young),
        );
        let arg1 = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"arg1".p(), AllocationType::Young),
        );
        let arg2 = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"arg2".p(), AllocationType::Young),
        );
        let result = <DirectHandle<String>>::from_handle(
            MessageFormatter::try_format(
                isolate,
                MessageTemplate::PropertyNotFunction,
                vector_of_initializer_list(initializer_list::of(&[arg0, arg1, arg2])),
            )
            .to_handle_checked(),
        );
        let expected = <DirectHandle<String>>::from_handle(isolate.factory().new_string_from_ascii_checked(
            c"'arg0' returned for property 'arg1' of object 'arg2' is not a function".p(),
            AllocationType::Young,
        ));
        check!(String::equals_isolate(isolate, result, expected), c"String::Equals(isolate, result, expected)");
    }
}

pub static STRINGS_TEST_FORMAT_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_format_message_test_test_info() {
    *STRINGS_TEST_FORMAT_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FormatMessage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1794,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1794,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1794,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestFormatMessageTest>(
                    TestFactoryImpl::<StringsTestFormatMessageTest>::new_strings_test_format_message_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestFormatMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_FORMAT_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestFormatMessageTestVtable {
    pub destroy: unsafe fn(*mut StringsTestFormatMessageTest),
    pub delete: unsafe fn(*mut StringsTestFormatMessageTest),
    pub set_up: unsafe fn(*mut StringsTestFormatMessageTest),
    pub tear_down: unsafe fn(*mut StringsTestFormatMessageTest),
    pub test_body: unsafe fn(*mut StringsTestFormatMessageTest),
    pub setup: unsafe fn(*mut StringsTestFormatMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_FORMAT_MESSAGE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestFormatMessageTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestFormatMessageTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress609831Test {
    pub base: TestWithContext,
}

rt::derives!(StringsTestRegress609831Test, base: TestWithContext);

impl StringsTestRegress609831Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let result = TestWithIsolate::run_js(self, c"String.fromCharCode(32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32)".p());
            check!(
                is_seq_one_byte_string(Utils::open_direct_handle_data(result.deref().cast()).deref_object()),
                c"IsSeqOneByteString(*v8::Utils::OpenDirectHandle(*result))"
            );
        }
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let result = TestWithIsolate::run_js(self, c"String.fromCharCode(432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432)".p());
        check!(
            is_seq_two_byte_string(Utils::open_direct_handle_data(result.deref().cast()).deref_object()),
            c"IsSeqTwoByteString(*v8::Utils::OpenDirectHandle(*result))"
        );
    }
}

pub static STRINGS_TEST_REGRESS609831_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_regress609831_test_test_info() {
    *STRINGS_TEST_REGRESS609831_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress609831".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1813,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1813,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1813,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestRegress609831Test>(
                    TestFactoryImpl::<StringsTestRegress609831Test>::new_strings_test_regress609831_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestRegress609831Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_REGRESS609831_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress609831TestVtable {
    pub destroy: unsafe fn(*mut StringsTestRegress609831Test),
    pub delete: unsafe fn(*mut StringsTestRegress609831Test),
    pub set_up: unsafe fn(*mut StringsTestRegress609831Test),
    pub tear_down: unsafe fn(*mut StringsTestRegress609831Test),
    pub test_body: unsafe fn(*mut StringsTestRegress609831Test),
    pub setup: unsafe fn(*mut StringsTestRegress609831Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REGRESS609831_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestRegress609831TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestRegress609831TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalStringIndexOfTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestExternalStringIndexOfTest, base: TestWithContext);

impl StringsTestExternalStringIndexOfTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let raw_string = c"abcdefghijklmnopqrstuvwxyz".p();
        let string = Ptr::to(&mut v8_primitive::String::new_external_one_byte(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()).cast::<StaticOneByteResource>(),
                StaticOneByteResource::new(raw_string),
            )
            .cast(),
        ))
        .to_local_checked();
        let global = self.v8_context().global();
        Ptr::to(&mut global.set(
            self.v8_context(),
            Local::from_local(TestWithIsolate::new_string(self, c"external".p())),
            Local::from_local(string),
        ))
        .from_just_move();
        let mut source: [i8; 22] = const { rt::chars(b"external.indexOf('%')") };
        let mut i: usize = 0;
        while i < rt::strlen(raw_string) {
            source[18] = *raw_string.add(i);
            let result_position = i as i32;
            check_eq!(
                result_position,
                Ptr::to(&mut TestWithIsolate::run_js(self, source.p().cast()).int32_value(self.v8_context()))
                    .from_just_move(),
                c"result_position == RunJS(source)->Int32Value(v8_context()).FromJust()"
            );
            i += 1;
        }
        check_eq!(-1, Ptr::to(&mut TestWithIsolate::run_js(self, c"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')".p()).int32_value(self.v8_context())).from_just_move(), c"-1 == RunJS(\"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')\") ->Int32Value(v8_context()) .FromJust()");
        check_eq!(
            1,
            Ptr::to(&mut TestWithIsolate::run_js(self, c"external.indexOf('', 1)".p()).int32_value(self.v8_context()))
                .from_just_move(),
            c"1 == RunJS(\"external.indexOf('', 1)\")->Int32Value(v8_context()).FromJust()"
        );
        check_eq!(
            -1,
            Ptr::to(&mut TestWithIsolate::run_js(self, c"external.indexOf('a', 1)".p()).int32_value(self.v8_context()))
                .from_just_move(),
            c"-1 == RunJS(\"external.indexOf('a', 1)\")->Int32Value(v8_context()).FromJust()"
        );
        check_eq!(
            -1,
            Ptr::to(&mut TestWithIsolate::run_js(self, c"external.indexOf('$')".p()).int32_value(self.v8_context()))
                .from_just_move(),
            c"-1 == RunJS(\"external.indexOf('$')\")->Int32Value(v8_context()).FromJust()"
        );
    }
}

pub static STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_external_string_index_of_test_test_info() {
    *STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalStringIndexOf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1833)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1833), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1833), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestExternalStringIndexOfTest>(TestFactoryImpl::<StringsTestExternalStringIndexOfTest>::new_strings_test_external_string_index_of_test())).0).release().cast())
    };
}

impl StringsTestExternalStringIndexOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalStringIndexOfTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub delete: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub set_up: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub test_body: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub setup: unsafe fn(*mut StringsTestExternalStringIndexOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalStringIndexOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestExternalStringIndexOfTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexData {
    pub string: Ptr<i8>,
    pub is_array_index: bool,
    pub array_index: u32,
    pub is_integer_index: bool,
    pub integer_index: usize,
}

pub unsafe fn test_string(isolate: Ptr<isolate::Isolate>, data: Ptr<IndexData>) {
    let s = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(data.string, AllocationType::Young),
    );
    if data.is_array_index {
        let mut index: u32 = 0;
        check!(s.as_array_index(index.p()), c"s->AsArrayIndex(&index)");
        check_eq!(data.array_index, index, c"data.array_index == index");
    }
    if data.is_integer_index {
        let mut index: usize = 0;
        check!(s.as_integer_index(index.p()), c"s->AsIntegerIndex(&index)");
        check_eq!(data.integer_index, index, c"data.integer_index == index");
        check!(Name::is_integer_index(s.ensure_raw_hash()), c"String::IsIntegerIndex(s->EnsureRawHash())");
        check!(s.has_hash_code(), c"s->HasHashCode()");
    }
    if !s.has_hash_code() {
        s.ensure_hash();
    }
    check!(s.has_hash_code(), c"s->HasHashCode()");
    if !data.is_integer_index {
        check!(Name::is_hash(s.raw_hash_field()), c"String::IsHash(s->raw_hash_field())");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestHashArrayIndexStringsTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestHashArrayIndexStringsTest, base: TestWithContext);

impl StringsTestHashArrayIndexStringsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let isolate = TestWithIsolate::i_isolate(self);
        let seed = HashSeed::from_isolate(isolate);
        // value
        // length
        let _cmp = BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
            StringHasher::make_array_index_hash_with_seed(0, 1, seed),
        ) == isolate.factory().zero_string().hash();
        rt::check!(_cmp, v8_fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 0 , 1 , seed)) == isolate->factory()->zero_string()->hash()");
        // value
        // length
        let _cmp = BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
            StringHasher::make_array_index_hash_with_seed(1, 1, seed),
        ) == isolate.factory().one_string().hash();
        rt::check!(_cmp, v8_fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 1 , 1 , seed)) == isolate->factory()->one_string()->hash()");
        check_eq!(0, StringHasher::decode_array_index_from_hash_field_with_seed(isolate.factory().zero_string().raw_hash_field(), seed), c"0u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->zero_string()->raw_hash_field(), seed)");
        check_eq!(1, StringHasher::decode_array_index_from_hash_field_with_seed(isolate.factory().one_string().raw_hash_field(), seed), c"1u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->one_string()->raw_hash_field(), seed)");
        // Valid length but not index.
        let mut tests: [IndexData; 16] = [
            IndexData {
                string: Ptr::new(rt::EMPTY.as_ptr()),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"123no".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"12345".p(),
                is_array_index: true,
                array_index: 12345,
                is_integer_index: true,
                integer_index: 12345,
            },
            IndexData {
                string: c"12345678".p(),
                is_array_index: true,
                array_index: 12345678,
                is_integer_index: true,
                integer_index: 12345678,
            },
            IndexData {
                string: c"1000000".p(),
                is_array_index: true,
                array_index: 1000000,
                is_integer_index: true,
                integer_index: 1000000,
            },
            IndexData {
                string: c"9999999".p(),
                is_array_index: true,
                array_index: 9999999,
                is_integer_index: true,
                integer_index: 9999999,
            },
            IndexData {
                string: c"10000000".p(),
                is_array_index: true,
                array_index: 10000000,
                is_integer_index: true,
                integer_index: 10000000,
            },
            /* max cached index */
            IndexData {
                string: c"16777215".p(),
                is_array_index: true,
                array_index: 16777215,
                is_integer_index: true,
                integer_index: 16777215,
            },
            IndexData {
                string: c"99999999".p(),
                is_array_index: true,
                array_index: 99999999,
                is_integer_index: true,
                integer_index: 99999999,
            },
            IndexData {
                string: c"4294967294".p(),
                is_array_index: true,
                array_index: 0xfffffffe,
                is_integer_index: true,
                integer_index: 0xfffffffe,
            },
            IndexData {
                string: c"4294967295".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967295,
            },
            IndexData {
                string: c"4294967296".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967296,
            },
            IndexData {
                string: c"9007199254740991".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 0x1fffffffffffff,
            },
            IndexData {
                string: c"9007199254740992".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551615".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551616".p(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
        ];
        let mut i: i32 = 0;
        let n = arraysize_2!(tests);
        while i < n {
            test_string(isolate, tests.p().cast::<IndexData>().offset(i as isize));
            i += 1;
        }
    }
}

pub static STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_hash_array_index_strings_test_test_info() {
    *STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"HashArrayIndexStrings".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1897)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1897), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1897), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestHashArrayIndexStringsTest>(TestFactoryImpl::<StringsTestHashArrayIndexStringsTest>::new_strings_test_hash_array_index_strings_test())).0).release().cast())
    };
}

impl StringsTestHashArrayIndexStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestHashArrayIndexStringsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub delete: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub set_up: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub tear_down: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub test_body: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub setup: unsafe fn(*mut StringsTestHashArrayIndexStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestHashArrayIndexStringsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestHashArrayIndexStringsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestArrayIndexHashRoundTripTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestArrayIndexHashRoundTripTest, base: TestWithContext);

impl StringsTestArrayIndexHashRoundTripTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let isolate = TestWithIsolate::i_isolate(self);
        let seed = HashSeed::from_isolate(isolate);
        let max_value: u32 = (1 << Name::ARRAY_INDEX_VALUE_BITS) - 1;
        let mut value: u32 = 0;
        while value <= max_value {
            let length: u32 = if value == 0 { 1 } else { rt::f64_to_u32(log10(value)).wrapping_add(1) };
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(value, length, seed);
            let decoded = StringHasher::decode_array_index_from_hash_field_with_seed(raw_hash_field, seed);
            check_eq!(value, decoded, c"value == decoded");
            value += 1;
        }
    }
}

pub static STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_array_index_hash_round_trip_test_test_info() {
    *STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayIndexHashRoundTrip".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1943)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1943), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1943), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestArrayIndexHashRoundTripTest>(TestFactoryImpl::<StringsTestArrayIndexHashRoundTripTest>::new_strings_test_array_index_hash_round_trip_test())).0).release().cast())
    };
}

impl StringsTestArrayIndexHashRoundTripTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestArrayIndexHashRoundTripTestVtable {
    pub destroy: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub delete: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub set_up: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub tear_down: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub test_body: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub setup: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestArrayIndexHashRoundTripTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestArrayIndexHashRoundTripTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringEqualsTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestStringEqualsTest, base: TestWithContext);

impl StringsTestStringEqualsTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let foo_str = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let bar_str = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"bar\0")),
            NewStringType::Normal,
        );
        let foo_str2 = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let two_byte_source = ascii_to_two_byte_string(c"foo".p());
        let foo_two_byte_str =
            Ptr::to(&mut v8_primitive::String::new_from_two_byte(isolate, two_byte_source, NewStringType::Normal, -1))
                .to_local_checked();
        delete_array(two_byte_source);
        check!(foo_str.string_equals(foo_str), c"foo_str->StringEquals(foo_str)");
        check!(!foo_str.string_equals(bar_str), c"!foo_str->StringEquals(bar_str)");
        check!(foo_str.string_equals(foo_str2), c"foo_str->StringEquals(foo_str2)");
        check!(foo_str.string_equals(foo_two_byte_str), c"foo_str->StringEquals(foo_two_byte_str)");
        check!(!bar_str.string_equals(foo_str2), c"!bar_str->StringEquals(foo_str2)");
    }
}

pub static STRINGS_TEST_STRING_EQUALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_equals_test_test_info() {
    *STRINGS_TEST_STRING_EQUALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StringEquals".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1960,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1960,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".p(),
                1960,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringsTestStringEqualsTest>(
                    TestFactoryImpl::<StringsTestStringEqualsTest>::new_strings_test_string_equals_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringsTestStringEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_TEST_STRING_EQUALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringEqualsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringEqualsTest),
    pub delete: unsafe fn(*mut StringsTestStringEqualsTest),
    pub set_up: unsafe fn(*mut StringsTestStringEqualsTest),
    pub tear_down: unsafe fn(*mut StringsTestStringEqualsTest),
    pub test_body: unsafe fn(*mut StringsTestStringEqualsTest),
    pub setup: unsafe fn(*mut StringsTestStringEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_EQUALS_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestStringEqualsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringsTestStringEqualsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalStringTest, base: TestWithContext);

impl StringsTestInternalizeExternalStringTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Create the string.
        let raw_string = c"external".p();
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
            OneByteResource::new(str_dup(raw_string), rt::strlen(raw_string)),
        );
        let string = <DirectHandle<String>>::from_handle(
            factory.new_external_string_from_one_byte(resource.cast()).to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is not uncached.
        let external = cast::<ExternalString, String, _, DirectHandle<ExternalString>>(string);
        check!(!external.is_uncached(), c"!external->is_uncached()");
        // Internalize successfully, without a copy.
        let internal = factory.internalize_string_direct_handle_external_string(external);
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        check!(string.equals(internal), c"string.equals(internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeExternalString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1996)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1996), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 1996), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalStringTest>(TestFactoryImpl::<StringsTestInternalizeExternalStringTest>::new_strings_test_internalize_external_string_test())).0).release().cast())
    };
}

impl StringsTestInternalizeExternalStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_VTABLE));
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached. Two byte version with genuine non-Latin-1
/// content; the 2-byte representation is preserved through internalization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalStringTwoByteTest, base: TestWithContext);

impl StringsTestInternalizeExternalStringTwoByteTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Build the buffer explicitly rather than via a u"..." literal: the
        // first code unit is a non-Latin-1 character (U+4E2D) so the content
        // stays 2-byte and the test exercises the in-place external -> internalized
        // path (otherwise internalization canonicalizes to a 1-byte copy; see
        // InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
        // bugs parsing UCN escapes inside char16_t literals, so we sidestep that
        // entirely.
        let data = new_array::<u16>(TEST_BODY_LENGTH);
        *data.add(0).m() = 0x4E2D;
        *data.add(1).m() = b'x' as u16;
        *data.add(2).m() = b't' as u16;
        *data.add(3).m() = b'e' as u16;
        *data.add(4).m() = b'r' as u16;
        *data.add(5).m() = b'n' as u16;
        *data.add(6).m() = b'a' as u16;
        *data.add(7).m() = b'l' as u16;
        let resource = rt::new_at(
            rt::operator_new(size_of::<Resource>()).cast::<Resource>(),
            Resource::new(data, TEST_BODY_LENGTH),
        );
        let string = <DirectHandle<String>>::from_handle(
            factory.new_external_string_from_two_byte(resource.cast()).to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is not uncached.
        let external = cast::<ExternalString, String, _, DirectHandle<ExternalString>>(string);
        check!(!external.is_uncached(), c"!external->is_uncached()");
        // Internalize successfully, without a copy.
        let internal = factory.internalize_string_direct_handle_external_string(external);
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        check!(string.equals(internal), c"string.equals(internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_two_byte_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeExternalStringTwoByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2021)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2021), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2021), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalStringTwoByteTest>(TestFactoryImpl::<StringsTestInternalizeExternalStringTwoByteTest>::new_strings_test_internalize_external_string_two_byte_test())).0).release().cast())
    };
}

/// Build the buffer explicitly rather than via a u"..." literal: the
/// first code unit is a non-Latin-1 character (U+4E2D) so the content
/// stays 2-byte and the test exercises the in-place external -> internalized
/// path (otherwise internalization canonicalizes to a 1-byte copy; see
/// InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
/// bugs parsing UCN escapes inside char16_t literals, so we sidestep that
/// entirely.
pub const TEST_BODY_LENGTH: usize = 8;

impl StringsTestInternalizeExternalStringTwoByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_VTABLE));
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached. Two byte version with genuine non-Latin-1
        // content; the 2-byte representation is preserved through internalization.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalStringTwoByteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// An external 2-byte string whose content fits in one byte is canonicalized
/// to a SeqOneByteString during internalization; identity is NOT preserved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalStringTwoByteOneByteContentTest, base: TestWithContext);

impl StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let raw_string = c"external".p();
        let resource = rt::new_at(
            rt::operator_new(size_of::<Resource>()).cast::<Resource>(),
            Resource::new(ascii_to_two_byte_string(raw_string), rt::strlen(raw_string)),
        );
        let string = <DirectHandle<String>>::from_handle(
            factory.new_external_string_from_two_byte(resource.cast()).to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(string.is_two_byte_representation(), c"string->IsTwoByteRepresentation()");
        let external = cast::<ExternalString, String, _, DirectHandle<ExternalString>>(string);
        check!(!external.is_uncached(), c"!external->is_uncached()");
        let internal = factory.internalize_string_direct_handle_external_string(external);
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
        check!(internal.is_one_byte_representation(), c"internal->IsOneByteRepresentation()");
        check!(!string.equals(internal), c"!string.equals(internal)");
        // The original external string is left untouched (no in-place transition).
        check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_two_byte_one_byte_content_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeExternalStringTwoByteOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2059)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2059), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2059), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalStringTwoByteOneByteContentTest>(TestFactoryImpl::<StringsTestInternalizeExternalStringTwoByteOneByteContentTest>::new_strings_test_internalize_external_string_two_byte_one_byte_content_test())).0).release().cast())
    };
}

impl StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_VTABLE));
        // An external 2-byte string whose content fits in one byte is canonicalized
        // to a SeqOneByteString during internalization; identity is NOT preserved.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
}

rt::derives!(UncachedExternalOneByteResource, base: ExternalOneByteStringResource);

impl UncachedExternalOneByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length: rt::strlen(data) };
        this.vptr = Ptr::new(rt::table!(UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResourceVtable {
    pub destroy: unsafe fn(*mut UncachedExternalOneByteResource),
    pub delete: unsafe fn(*mut UncachedExternalOneByteResource),
    pub is_cacheable: unsafe fn(*const UncachedExternalOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut UncachedExternalOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UncachedExternalOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UncachedExternalOneByteResource),
    pub lock: unsafe fn(*const UncachedExternalOneByteResource),
    pub unlock: unsafe fn(*const UncachedExternalOneByteResource),
    pub data: unsafe fn(*const UncachedExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
}

pub static UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<UncachedExternalOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UncachedExternalOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

/// Show that we can internalize an external uncached string, by creating a copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalStringUncachedWithCopyTest, base: TestWithContext);

impl StringsTestInternalizeExternalStringUncachedWithCopyTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Create the string.
        let raw_string = c"external".p();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalOneByteResource>()).cast::<UncachedExternalOneByteResource>(),
            UncachedExternalOneByteResource::new(str_dup(raw_string)),
        );
        let string = factory.new_external_string_from_one_byte(resource.cast()).to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is uncached.
        let external = cast::<ExternalString, String, _, Handle_2<ExternalString>>(string);
        check!(external.is_uncached(), c"external->is_uncached()");
        // Internalize successfully, with a copy.
        let internal = <DirectHandle<String>>::from_handle(factory.internalize_string_external_string(external));
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_uncached_with_copy_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeExternalStringUncachedWithCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2100)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2100), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTest>(TestFactoryImpl::<StringsTestInternalizeExternalStringUncachedWithCopyTest>::new_strings_test_internalize_external_string_uncached_with_copy_test())).0).release().cast())
    };
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_VTABLE));
        // Show that we can internalize an external uncached string, by creating a copy.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub setup:
        unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringUncachedWithCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalStringUncachedWithCopyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResource {
    pub base: ExternalStringResource,
    pub data: Ptr<u16>,
    pub length: usize,
}

rt::derives!(UncachedExternalResource, base: ExternalStringResource);

impl UncachedExternalResource {
    #[inline]
    pub unsafe fn new(data: Ptr<u16>) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.vptr = Ptr::new(rt::table!(UNCACHED_EXTERNAL_RESOURCE_VTABLE));
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNCACHED_EXTERNAL_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResourceVtable {
    pub destroy: unsafe fn(*mut UncachedExternalResource),
    pub delete: unsafe fn(*mut UncachedExternalResource),
    pub is_cacheable: unsafe fn(*const UncachedExternalResource) -> bool,
    pub unaccount: unsafe fn(*mut UncachedExternalResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const UncachedExternalResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UncachedExternalResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UncachedExternalResource),
    pub lock: unsafe fn(*const UncachedExternalResource),
    pub unlock: unsafe fn(*const UncachedExternalResource),
    pub data: unsafe fn(*const UncachedExternalResource) -> *const u16,
    pub length: unsafe fn(*const UncachedExternalResource) -> usize,
}

pub static UNCACHED_EXTERNAL_RESOURCE_VTABLE: rt::Const<(rt::VTable<UncachedExternalResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UncachedExternalResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

/// Show that we can internalize an external uncached string, by creating a copy.
/// Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest, base: TestWithContext);

impl StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Create the string.
        let raw_string = c"external".p();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalResource>()).cast::<UncachedExternalResource>(),
            UncachedExternalResource::new(ascii_to_two_byte_string(raw_string)),
        );
        let string = factory.new_external_string_from_two_byte(resource.cast()).to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is uncached.
        let external = cast::<ExternalString, String, _, Handle_2<ExternalString>>(string);
        check!(external.is_uncached(), c"external->is_uncached()");
        // Internalize successfully, with a copy.
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        let internal = <DirectHandle<String>>::from_handle(factory.internalize_string_external_string(external));
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_uncached_with_copy_two_byte_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeExternalStringUncachedWithCopyTwoByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2142)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2142), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest>(TestFactoryImpl::<StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest>::new_strings_test_internalize_external_string_uncached_with_copy_two_byte_test())).0).release().cast())
    };
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_VTABLE));
        // Show that we can internalize an external uncached string, by creating a copy.
        // Two byte version.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub setup: unsafe fn(
        *mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through make_external. One byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestCheckCachedDataInternalExternalUncachedStringTest, base: TestWithContext);

impl StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small = c"smol".p();
        let string = <DirectHandle<String>>::from_handle(
            factory.internalize_string_string(factory.new_string_from_ascii_checked(raw_small, AllocationType::Young)),
        );
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
            OneByteResource::new(str_dup(raw_small), rt::strlen(raw_small)),
        );
        // Check it is external, internalized, and uncached with a cacheable resource.
        String::make_external_external_one_byte_string_resource(
            TestWithIsolate::i_isolate(self),
            string,
            resource.cast(),
        );
        check!(string.is_one_byte_representation(), c"string->IsOneByteRepresentation()");
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string = cast::<ExternalOneByteString, String, _, DirectHandle<ExternalOneByteString>>(string);
        check!(external_string.is_uncached(), c"external_string->is_uncached()");
        check!(external_string.resource().dyn_is_cacheable(), c"external_string->resource()->IsCacheable()");
        check_not_null!(
            external_string.resource().cached_data(),
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        check_eq!(
            external_string.resource().cached_data(),
            external_string.resource().data(),
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_check_cached_data_internal_external_uncached_string_test_test_info() {
    *STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckCachedDataInternalExternalUncachedString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2167)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2167), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTest>(TestFactoryImpl::<StringsTestCheckCachedDataInternalExternalUncachedStringTest>::new_strings_test_check_cached_data_internal_external_uncached_string_test())).0).release().cast())
    };
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_VTABLE));
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through make_external. One byte version.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub delete: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub set_up: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub tear_down: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub test_body: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub setup: unsafe fn(
        *mut StringsTestCheckCachedDataInternalExternalUncachedStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through make_external. Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    pub base: TestWithContext,
}

rt::derives!(StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest, base: TestWithContext);

impl StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small = Ptr::new((const { &rt::utf16::<3>("🤓") }).as_ptr());
        let mut len: usize = 0;
        let two_byte = ascii_to_two_byte_string_u16(raw_small, len.p());
        let string = <DirectHandle<String>>::from_handle(
            factory.internalize_string_string(
                factory
                    .new_string_from_two_byte(vector_of_with_size(two_byte, len), AllocationType::Young)
                    .to_handle_checked(),
            ),
        );
        let resource =
            rt::new_at(rt::operator_new(size_of::<Resource>()).cast::<Resource>(), Resource::new(two_byte, len));
        // Check it is external, internalized, and uncached with a cacheable resource.
        String::make_external(TestWithIsolate::i_isolate(self), string, resource.cast());
        check!(string.is_two_byte_representation(), c"string->IsTwoByteRepresentation()");
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string = cast::<ExternalTwoByteString, String, _, DirectHandle<ExternalTwoByteString>>(string);
        check!(external_string.is_uncached(), c"external_string->is_uncached()");
        check!(external_string.resource().dyn_is_cacheable(), c"external_string->resource()->IsCacheable()");
        check_not_null!(
            external_string.resource().cached_data(),
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        check_eq!(
            external_string.resource().cached_data(),
            external_string.resource().data(),
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_strings_test_check_cached_data_internal_external_uncached_string_two_byte_test_test_info() {
    *STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckCachedDataInternalExternalUncachedStringTwoByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2200)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2200), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2200), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest>(TestFactoryImpl::<StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest>::new_strings_test_check_cached_data_internal_external_uncached_string_two_byte_test())).0).release().cast())
    };
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_VTABLE));
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through make_external. Two byte version.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub setup: unsafe fn(
        *mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    pub base: TestWithPlatform,
}

rt::derives!(StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest, base: TestWithPlatform);

impl StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    pub unsafe fn test_body(&self) {
        // This tag value has been picked arbitrarily between 0 and
        // V8_EXTERNAL_POINTER_TAG_COUNT.
        rt::object!(m = Mutex::construct());
        rt::object!(cv = ConditionVariable::construct());
        rt::object!(worker_thread = TestBodyWorkerThread::construct(m, cv));
        check!(worker_thread.start(), c"worker_thread.Start()");
        {
            let _guard = rt::scoped(MutexGuard::new(m));
            if !worker_thread.did_enter_loop() {
                cv.wait(m);
            }
        }
        worker_thread.terminate_execution();
        worker_thread.join();
    }
}

pub static STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_uninitialized_test_check_intl_segment_iterator_terminate_execution_interrupt_test_test_info()
 {
    *STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckIntlSegmentIteratorTerminateExecutionInterrupt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2234)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2234), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/strings/strings-unittest.cc".p(), 2234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest>(TestFactoryImpl::<StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest>::new_strings_uninitialized_test_check_intl_segment_iterator_terminate_execution_interrupt_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyWorkerThread {
    pub base: SandboxableThread,
    pub did_enter_loop: bool,
    pub isolate: Ptr<Isolate>,
    pub m: Ptr<Mutex>,
    pub cv: Ptr<ConditionVariable>,
}

rt::derives!(TestBodyWorkerThread, base: SandboxableThread);

impl TestBodyWorkerThread {
    #[inline]
    pub unsafe fn destroy(&self) { SandboxableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, m: Ptr<Mutex>, cv: Ptr<ConditionVariable>) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"WorkerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TEST_BODY_WORKER_THREAD_VTABLE));
        self.m().did_enter_loop = false;
        self.m().isolate = Ptr::null();
        self.m().m = m;
        self.m().cv = cv;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        self.m().isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            let global = ObjectTemplate::make(self.isolate, Local::new());
            let wrapper = Local::<Value>::from_local_external(External::make(self.isolate, self.p().cast(), 23));
            global.set_isolate(
                self.isolate,
                c"notifyCV".p(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    self.isolate,
                    Some(Self::notify_callback_plain),
                    Local::<Data>::from_local_value(wrapper),
                    Local::new(),
                    0,
                    ConstructorBehavior::Throw,
                    SideEffectType::HasNoSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            let context = Context::make(
                self.isolate,
                Ptr::null(),
                MaybeLocal::from_local(global),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(self.isolate));
            let result = try_run_js(self.isolate, context, c"const kSize = 4 * 1024 * 1024;\nconst baseText = 'Super big, super bad, itty bitty teeny weeny mellow yellow stringy wingy. ';\nlet text = baseText.repeat(((kSize / baseText.length) + 1) | 0);\nlet iter = new Intl.Segmenter('en', { granularity: 'word' }).segment(text);\nnotifyCV(); /* Signal CV that we are ready for interrupt */\nArray.from(iter)\n".p());
            check!(result.is_empty(), c"result.IsEmpty()");
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        }
        self.isolate.dispose();
    }

    #[inline]
    pub unsafe fn terminate_execution(&self) { self.isolate.terminate_execution(); }

    #[inline]
    pub unsafe fn notify_cv(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.m));
        self.cv.notify_one();
    }

    #[inline]
    pub unsafe fn did_enter_loop(&self) -> bool { self.did_enter_loop }

    #[inline]
    pub unsafe fn unwrap(value: Local<Value>) -> Ptr<Self> {
        check!(value.is_external(), c"value->IsExternal()");
        value.as_external().value(23).cast()
    }

    #[inline]
    pub unsafe fn notify_callback(args: Ptr<FunctionCallbackInfo<Value>>) {
        let self_ = Self::unwrap(args.data_v2().as_value());
        {
            let _guard = rt::scoped(MutexGuard::from_mutex(self_.m));
            self_.m().did_enter_loop = true;
        }
        self_.notify_cv();
    }

    pub unsafe fn notify_callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::notify_callback(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyWorkerThreadVtable {
    pub destroy: unsafe fn(*mut TestBodyWorkerThread),
    pub delete: unsafe fn(*mut TestBodyWorkerThread),
    pub run: unsafe fn(*mut TestBodyWorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TestBodyWorkerThread),
    pub dispatch: unsafe fn(*mut TestBodyWorkerThread),
}

impl rt::Destroy for TestBodyWorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyWorkerThread) { TestBodyWorkerThread::destroy(&*this) }
}

pub static TEST_BODY_WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodyWorkerThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestBodyWorkerThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

impl StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub delete: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub set_up: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub tear_down: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub test_body: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub setup: unsafe fn(
        *mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_VTABLE: rt::Const<
    (rt::VTable<StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
