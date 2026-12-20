// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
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
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h

use crate::imports::{
    __errno_location, abort, cerr, close, fclose, fdopen, fflush, fileno, fopen, getenv, isatty, pthread_getspecific,
    pthread_key_create, pthread_key_delete, pthread_mutex_destroy, pthread_mutex_init, pthread_mutex_lock,
    pthread_mutex_unlock, pthread_self, pthread_setspecific, strcasecmp, strerror, write,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::ctype::{isalnum, isalpha, isdigit, islower, isspace, isupper, isxdigit, tolower, toupper};
use crate::lib::pthread::pthread_equal;
use crate::lib::regex::regex;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::{pthread_mutex_t, pthread_mutexattr_t};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ValueHolderFactory_1bc62, __Cr_unique_ptr_ValueHolderFactory_83256,
    __Cr_unique_ptr_ValueHolderFactory_ce79c,
};
use crate::test_::common::copies::lib::__vector::vector::vector_TraceInfo;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Sequence;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultReporterInterface;
use crate::third_party::googletest::src::googletest::src::gtest::IsTrue;

// A simple C++ wrapper for <regex.h> or <regex>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE {
    pub pattern_: string,
    pub is_valid_: bool,
    pub regex_: regex,
}

impl RE {
    // Constructs an RE from a string.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, regex: *const string) {
        string::ctor(&raw mut (*this).pattern_);
        regex::ctor(&raw mut (*this).regex_);
        Self::Init(this, string::c_str(regex));
    }

    // Returns the string representation of the regex.
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).pattern_) }

    // FullMatch(str, re) returns true if and only if regular expression re
    // matches the entire str.
    // PartialMatch(str, re) returns true if and only if regular expression re
    // matches a substring of str (including str itself).
    #[inline]
    pub unsafe fn FullMatch_string_ref(str_: *const string, re: *const Self) -> bool {
        Self::FullMatch(string::c_str(str_), re)
    }

    #[inline]
    pub unsafe fn PartialMatch_string_ref(str_: *const string, re: *const Self) -> bool {
        Self::PartialMatch(string::c_str(str_), re)
    }
}

pub type GTestLogSeverity = u32;
pub const GTEST_INFO: GTestLogSeverity = 0;
pub const GTEST_WARNING: GTestLogSeverity = 1;
pub const GTEST_ERROR: GTestLogSeverity = 2;
pub const GTEST_FATAL: GTestLogSeverity = 3;

// Formats log entry severity, provides a stream object for streaming the
// log message, and terminates the message with a newline when going out of
// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestLog {
    pub severity_: GTestLogSeverity,
}

impl rt::Destroy for GTestLog {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestLog) { GTestLog::dtor(this) }
}

impl GTestLog {
    #[inline]
    pub unsafe fn GetStream(this: *mut Self) -> *mut ostream { cerr.p() }
}

#[inline]
pub unsafe fn FlushInfoLog() { fflush(std::ptr::null_mut::<_IO_FILE>()); }

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
//
// Use ImplicitCast_ as a safe version of static_cast for upcasting in
// the type hierarchy (e.g. casting a Foo* to a SuperclassOfFoo* or a
// const Foo*).  When you use ImplicitCast_, the compiler checks that
// the cast is safe.  Such explicit ImplicitCast_s are necessary in
// surprisingly many situations where C++ demands an exact type match
// instead of an argument type convertible to a target type.
//
// The syntax for using ImplicitCast_ is the same as for static_cast:
//
//   ImplicitCast_<ToType>(expr)
//
// ImplicitCast_ would have been part of the C++ standard library,
// but the proposal was submitted too late.  It will probably make
// its way into the language in the future.
//
// This relatively ugly name is intentional. It prevents clashes with
// similar functions users may have (e.g., implicit_cast). The internal
// namespace alone is not enough because the function can be found by ADL.
#[inline]
pub unsafe fn ImplicitCast__const_void_ptr(x: *const rt::c_void) -> *const rt::c_void { x }

// Downcasts the pointer of type Base to Derived.
// Derived must be a subclass of Base. The parameter MUST
// point to a class of type Derived, not any subclass of it.
// When RTTI is available, the function performs a runtime
// check to enforce this.
pub unsafe fn CheckedDowncastToActualType_ValueHolder_88f6(
    base: *mut ThreadLocalValueHolderBase,
) -> *mut ThreadLocal_vector_TraceInfo_ValueHolder {
    base as *mut ThreadLocal_vector_TraceInfo_ValueHolder
}

pub unsafe fn CheckedDowncastToActualType_ValueHolder_0e72(
    base: *mut ThreadLocalValueHolderBase,
) -> *mut ThreadLocal_Sequence_ptr_ValueHolder {
    base as *mut ThreadLocal_Sequence_ptr_ValueHolder
}

pub unsafe fn CheckedDowncastToActualType_ValueHolder_fec1(
    base: *mut ThreadLocalValueHolderBase,
) -> *mut ThreadLocal_a690_ValueHolder {
    base as *mut ThreadLocal_a690_ValueHolder
}

// MutexBase and Mutex implement mutex on pthreads-based platforms.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexBase {
    pub mutex_: pthread_mutex_t,
    // has_owner_ indicates whether the owner_ field below contains a valid thread
    // ID and is therefore safe to inspect (e.g., to use in pthread_equal()). All
    // accesses to the owner_ field should be protected by a check of this field.
    // An alternative might be to memset() owner_ to all zeros, but there's no
    // guarantee that a zero'd pthread_t is necessarily invalid or even different
    // from pthread_self().
    pub has_owner_: bool,
    pub owner_: usize,
}

impl MutexBase {
    // Acquires this mutex.
    #[inline]
    pub unsafe fn lock(this: *mut Self) {
        let gtest_error = pthread_mutex_lock(&raw mut (*this).mutex_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1716,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_mutex_lock(&mutex_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        (*this).owner_ = pthread_self();
        (*this).has_owner_ = true;
    }

    // Releases this mutex.
    #[inline]
    pub unsafe fn unlock(this: *mut Self) {
        // Since the lock is being released the owner_ field should no longer be
        // considered valid. We don't protect writing to has_owner_ here, as it's
        // the caller's responsibility to ensure that the current thread holds the
        // mutex when this is called.
        (*this).has_owner_ = false;
        let gtest_error = pthread_mutex_unlock(&raw mut (*this).mutex_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1728,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_mutex_unlock(&mutex_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
    }

    // Does nothing if the current thread holds the mutex. Otherwise, crashes
    // with high probability.
    #[inline]
    pub unsafe fn AssertHeld(this: *const Self) {
        if !IsTrue((*this).has_owner_ && pthread_equal((*this).owner_, pthread_self()) != 0) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1734,
                );
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition has_owner_ && pthread_equal(owner_, pthread_self()) failed. ".as_ptr(),
                        ),
                        c"The current thread is not holding the mutex @".as_ptr(),
                    ),
                    this as *const rt::c_void,
                )
            };
        }
    }
}

// The Mutex class can only be used for mutexes created at runtime. It
// shares its API with MutexBase otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub base: MutexBase,
}

impl Mutex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let gtest_error = pthread_mutex_init(&raw mut (*this).base.mutex_, std::ptr::null::<pthread_mutexattr_t>());
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1775,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_mutex_init(&mutex_, nullptr)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        (*this).base.has_owner_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let gtest_error = pthread_mutex_destroy(&raw mut (*this).base.mutex_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1778,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_mutex_destroy(&mutex_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
    }
}

// We cannot name this class MutexLock because the ctor declaration would
// conflict with a macro named MutexLock, which is defined on some
// platforms. That macro is used as a defensive measure to prevent against
// inadvertent misuses of MutexLock like "MutexLock(&mu)" rather than
// "MutexLock l(&mu)".  Hence the typedef trick below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestMutexLock {
    pub mutex_: *mut MutexBase,
}

impl rt::Destroy for GTestMutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestMutexLock) { GTestMutexLock::dtor(this) }
}

impl GTestMutexLock {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mutex: *mut MutexBase) {
        (*this).mutex_ = mutex;
        MutexBase::lock((*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutexBase::unlock((*this).mutex_); }
}

// pthread_key_create() requires DeleteThreadLocalValue() to have
// C-linkage.  Therefore it cannot be templatized to access
// ThreadLocal<T>.  Hence the need for class
// ThreadLocalValueHolderBase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderBase_vtable {
    pub destroy: unsafe fn(*mut ThreadLocalValueHolderBase),
    pub delete: unsafe fn(*mut ThreadLocalValueHolderBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderBase {
    pub vptr: *const rt::Table,
}

pub static ThreadLocalValueHolderBase_VTABLE: rt::Const<(rt::VTable<ThreadLocalValueHolderBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadLocalValueHolderBase_vtable {
            destroy: ThreadLocalValueHolderBase::dtor,
            delete: |p0| unsafe {
                ThreadLocalValueHolderBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ThreadLocalValueHolderBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ThreadLocalValueHolderBase_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[inline]
pub unsafe fn DeleteThreadLocalValue(value_holder: *mut rt::c_void) {
    if !(value_holder as *mut ThreadLocalValueHolderBase).is_null() {
        ((**(value_holder as *const *const ThreadLocalValueHolderBase_vtable)).delete)(
            value_holder as *mut ThreadLocalValueHolderBase,
        );
    }
}

// Implements thread-local storage on pthreads-based systems.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo {
    // A key pthreads uses for looking up per-thread values.
    pub key_: u32,
    pub default_factory_: __Cr_unique_ptr_ValueHolderFactory_1bc62,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr {
    // A key pthreads uses for looking up per-thread values.
    pub key_: u32,
    pub default_factory_: __Cr_unique_ptr_ValueHolderFactory_ce79c,
}

impl rt::Destroy for ThreadLocal_Sequence_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadLocal_Sequence_ptr) { ThreadLocal_Sequence_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690 {
    // A key pthreads uses for looking up per-thread values.
    pub key_: u32,
    pub default_factory_: __Cr_unique_ptr_ValueHolderFactory_83256,
}

impl ThreadLocal_vector_TraceInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            key_: Self::CreateKey(),
            default_factory_: __Cr_unique_ptr_ValueHolderFactory_1bc62::new_73fa(rt::new_at(
                rt::operator_new(size_of::<ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory>())
                    as *mut ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory,
                ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory::new(),
            )
                as *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory),
        }
    }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            key_: Self::CreateKey(),
            default_factory_: __Cr_unique_ptr_ValueHolderFactory_ce79c::new_8c46(rt::new_at(
                rt::operator_new(size_of::<ThreadLocal_Sequence_ptr_DefaultValueHolderFactory>())
                    as *mut ThreadLocal_Sequence_ptr_DefaultValueHolderFactory,
                ThreadLocal_Sequence_ptr_DefaultValueHolderFactory::new(),
            )
                as *mut ThreadLocal_Sequence_ptr_ValueHolderFactory),
        }
    }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn new(value: *const *mut TestPartResultReporterInterface) -> Self {
        Self {
            key_: Self::CreateKey(),
            default_factory_: __Cr_unique_ptr_ValueHolderFactory_83256::new_3d68(rt::new_at(
                rt::operator_new(size_of::<ThreadLocal_a690_InstanceValueHolderFactory>())
                    as *mut ThreadLocal_a690_InstanceValueHolderFactory,
                ThreadLocal_a690_InstanceValueHolderFactory::new(*value),
            )
                as *mut ThreadLocal_a690_ValueHolderFactory),
        }
    }
}

impl ThreadLocal_vector_TraceInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroys the managed object for the current thread, if any.
        DeleteThreadLocalValue(pthread_getspecific((*this).key_));
        let gtest_error = pthread_key_delete((*this).key_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1837,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_delete(key_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        __Cr_unique_ptr_ValueHolderFactory_1bc62::dtor(&raw mut (*this).default_factory_);
    }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroys the managed object for the current thread, if any.
        DeleteThreadLocalValue(pthread_getspecific((*this).key_));
        let gtest_error = pthread_key_delete((*this).key_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1837,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_delete(key_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        __Cr_unique_ptr_ValueHolderFactory_ce79c::dtor(&raw mut (*this).default_factory_);
    }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroys the managed object for the current thread, if any.
        DeleteThreadLocalValue(pthread_getspecific((*this).key_));
        let gtest_error = pthread_key_delete((*this).key_);
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1837,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_delete(key_)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        __Cr_unique_ptr_ValueHolderFactory_83256::dtor(&raw mut (*this).default_factory_);
    }
}

impl ThreadLocal_vector_TraceInfo {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut vector_TraceInfo { Self::GetOrCreateValue(this) }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut *mut Sequence { Self::GetOrCreateValue(this) }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut *mut TestPartResultReporterInterface { Self::GetOrCreateValue(this) }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn pointer_const(this: *const Self) -> *const *mut Sequence { Self::GetOrCreateValue(this) }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn pointer_const(this: *const Self) -> *const *mut TestPartResultReporterInterface {
        Self::GetOrCreateValue(this)
    }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const *mut Sequence { Self::pointer_const(this) }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const *mut TestPartResultReporterInterface { Self::pointer_const(this) }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn set(this: *mut Self, value: *mut Sequence) { *Self::pointer(this) = value; }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn set(this: *mut Self, value: *mut TestPartResultReporterInterface) { *Self::pointer(this) = value; }
}

// Holds a value of type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_ValueHolder {
    pub base: ThreadLocalValueHolderBase,
    pub value_: vector_TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_ValueHolder_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_vector_TraceInfo_ValueHolder),
    pub delete: unsafe fn(*mut ThreadLocal_vector_TraceInfo_ValueHolder),
}

pub static ThreadLocal_vector_TraceInfo_ValueHolder_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_vector_TraceInfo_ValueHolder_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_vector_TraceInfo_ValueHolder_vtable {
        destroy: ThreadLocal_vector_TraceInfo_ValueHolder::dtor,
        delete: |p0| unsafe {
            ThreadLocal_vector_TraceInfo_ValueHolder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ThreadLocal_vector_TraceInfo_ValueHolder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ThreadLocal_vector_TraceInfo_ValueHolder_VTABLE.0.0.slots as *const rt::Table;
        vector_TraceInfo::dtor(&raw mut (*this).value_);
        ThreadLocalValueHolderBase::dtor(this as *mut ThreadLocalValueHolderBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_ValueHolder {
    pub base: ThreadLocalValueHolderBase,
    pub value_: *mut Sequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_ValueHolder_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_Sequence_ptr_ValueHolder),
    pub delete: unsafe fn(*mut ThreadLocal_Sequence_ptr_ValueHolder),
}

pub static ThreadLocal_Sequence_ptr_ValueHolder_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_Sequence_ptr_ValueHolder_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_Sequence_ptr_ValueHolder_vtable {
        destroy: ThreadLocal_Sequence_ptr_ValueHolder::dtor,
        delete: |p0| unsafe {
            ThreadLocal_Sequence_ptr_ValueHolder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ThreadLocal_Sequence_ptr_ValueHolder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadLocalValueHolderBase::dtor(this as *mut ThreadLocalValueHolderBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_ValueHolder {
    pub base: ThreadLocalValueHolderBase,
    pub value_: *mut TestPartResultReporterInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_ValueHolder_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_a690_ValueHolder),
    pub delete: unsafe fn(*mut ThreadLocal_a690_ValueHolder),
}

pub static ThreadLocal_a690_ValueHolder_VTABLE: rt::Const<(rt::VTable<ThreadLocal_a690_ValueHolder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadLocal_a690_ValueHolder_vtable {
            destroy: ThreadLocal_a690_ValueHolder::dtor,
            delete: |p0| unsafe {
                ThreadLocal_a690_ValueHolder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ThreadLocal_a690_ValueHolder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadLocalValueHolderBase::dtor(this as *mut ThreadLocalValueHolderBase); }
}

impl ThreadLocal_vector_TraceInfo_ValueHolder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value_: vector_TraceInfo::new() };
        this.base.vptr = &raw const ThreadLocal_vector_TraceInfo_ValueHolder_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ThreadLocal_Sequence_ptr_ValueHolder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value_: std::ptr::null_mut::<Sequence>() };
        this.base.vptr = &raw const ThreadLocal_Sequence_ptr_ValueHolder_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ThreadLocal_a690_ValueHolder {
    #[inline]
    pub unsafe fn new(value: *mut TestPartResultReporterInterface) -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value_: value };
        this.base.vptr = &raw const ThreadLocal_a690_ValueHolder_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ThreadLocal_vector_TraceInfo_ValueHolder {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut vector_TraceInfo { &raw mut (*this).value_ }
}

impl ThreadLocal_Sequence_ptr_ValueHolder {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut *mut Sequence { &raw mut (*this).value_ }
}

impl ThreadLocal_a690_ValueHolder {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut *mut TestPartResultReporterInterface { &raw mut (*this).value_ }
}

impl ThreadLocal_vector_TraceInfo {
    #[inline]
    pub unsafe fn CreateKey() -> u32 {
        let mut key: u32 = 0;
        let gtest_error = pthread_key_create(
            &raw mut key,
            rt::c_callback(Some(DeleteThreadLocalValue as unsafe fn(*mut rt::c_void))),
        );
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1865,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_create(&key, &DeleteThreadLocalValue)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        key
    }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn CreateKey() -> u32 {
        let mut key: u32 = 0;
        let gtest_error = pthread_key_create(
            &raw mut key,
            rt::c_callback(Some(DeleteThreadLocalValue as unsafe fn(*mut rt::c_void))),
        );
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1865,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_create(&key, &DeleteThreadLocalValue)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        key
    }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn CreateKey() -> u32 {
        let mut key: u32 = 0;
        let gtest_error = pthread_key_create(
            &raw mut key,
            rt::c_callback(Some(DeleteThreadLocalValue as unsafe fn(*mut rt::c_void))),
        );
        if gtest_error != 0 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1865,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"pthread_key_create(&key, &DeleteThreadLocalValue)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        key
    }
}

impl ThreadLocal_vector_TraceInfo {
    #[inline]
    pub unsafe fn GetOrCreateValue(this: *const Self) -> *mut vector_TraceInfo {
        let holder = pthread_getspecific((*this).key_) as *mut ThreadLocalValueHolderBase;
        if !holder.is_null() {
            return ThreadLocal_vector_TraceInfo_ValueHolder::pointer(CheckedDowncastToActualType_ValueHolder_88f6(
                holder,
            ));
        }
        let this_1 = (*this).default_factory_.op_arrow() as *const ThreadLocal_vector_TraceInfo_ValueHolderFactory;
        let new_holder: *mut ThreadLocal_vector_TraceInfo_ValueHolder =
            ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory::MakeNewHolder(
                this_1 as *const ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory,
            );
        let holder_base = new_holder as *mut ThreadLocalValueHolderBase;
        let gtest_error = pthread_setspecific((*this).key_, holder_base as *const rt::c_void);
        if gtest_error != 0 {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1878,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_2.live()),
                            c"pthread_setspecific(key_, holder_base)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        ThreadLocal_vector_TraceInfo_ValueHolder::pointer(new_holder)
    }
}

impl ThreadLocal_Sequence_ptr {
    #[inline]
    pub unsafe fn GetOrCreateValue(this: *const Self) -> *mut *mut Sequence {
        let holder = pthread_getspecific((*this).key_) as *mut ThreadLocalValueHolderBase;
        if !holder.is_null() {
            return ThreadLocal_Sequence_ptr_ValueHolder::pointer(CheckedDowncastToActualType_ValueHolder_0e72(holder));
        }
        let this_1 = (*this).default_factory_.op_arrow() as *const ThreadLocal_Sequence_ptr_ValueHolderFactory;
        let new_holder: *mut ThreadLocal_Sequence_ptr_ValueHolder =
            ThreadLocal_Sequence_ptr_DefaultValueHolderFactory::MakeNewHolder(
                this_1 as *const ThreadLocal_Sequence_ptr_DefaultValueHolderFactory,
            );
        let holder_base = new_holder as *mut ThreadLocalValueHolderBase;
        let gtest_error = pthread_setspecific((*this).key_, holder_base as *const rt::c_void);
        if gtest_error != 0 {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1878,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_2.live()),
                            c"pthread_setspecific(key_, holder_base)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        ThreadLocal_Sequence_ptr_ValueHolder::pointer(new_holder)
    }
}

impl ThreadLocal_a690 {
    #[inline]
    pub unsafe fn GetOrCreateValue(this: *const Self) -> *mut *mut TestPartResultReporterInterface {
        let holder = pthread_getspecific((*this).key_) as *mut ThreadLocalValueHolderBase;
        if !holder.is_null() {
            return ThreadLocal_a690_ValueHolder::pointer(CheckedDowncastToActualType_ValueHolder_fec1(holder));
        }
        let this_1 = (*this).default_factory_.op_arrow() as *const ThreadLocal_a690_ValueHolderFactory;
        let new_holder: *mut ThreadLocal_a690_ValueHolder = ThreadLocal_a690_InstanceValueHolderFactory::MakeNewHolder(
            this_1 as *const ThreadLocal_a690_InstanceValueHolderFactory,
        );
        let holder_base = new_holder as *mut ThreadLocalValueHolderBase;
        let gtest_error = pthread_setspecific((*this).key_, holder_base as *const rt::c_void);
        if gtest_error != 0 {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1878,
                );
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_2.live()),
                            c"pthread_setspecific(key_, holder_base)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                )
            };
        }
        ThreadLocal_a690_ValueHolder::pointer(new_holder)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_ValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_vector_TraceInfo_ValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_vector_TraceInfo_ValueHolderFactory),
    pub MakeNewHolder: unsafe fn(
        *const ThreadLocal_vector_TraceInfo_ValueHolderFactory,
    ) -> *mut ThreadLocal_vector_TraceInfo_ValueHolder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_ValueHolderFactory {
    pub vptr: *const rt::Table,
}

pub static ThreadLocal_vector_TraceInfo_ValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_vector_TraceInfo_ValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_vector_TraceInfo_ValueHolderFactory_vtable {
        destroy: ThreadLocal_vector_TraceInfo_ValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_vector_TraceInfo_ValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_ValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_Sequence_ptr_ValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_Sequence_ptr_ValueHolderFactory),
    pub MakeNewHolder:
        unsafe fn(*const ThreadLocal_Sequence_ptr_ValueHolderFactory) -> *mut ThreadLocal_Sequence_ptr_ValueHolder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_ValueHolderFactory {
    pub vptr: *const rt::Table,
}

pub static ThreadLocal_Sequence_ptr_ValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_Sequence_ptr_ValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_Sequence_ptr_ValueHolderFactory_vtable {
        destroy: ThreadLocal_Sequence_ptr_ValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_Sequence_ptr_ValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_ValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_a690_ValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_a690_ValueHolderFactory),
    pub MakeNewHolder: unsafe fn(*const ThreadLocal_a690_ValueHolderFactory) -> *mut ThreadLocal_a690_ValueHolder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_ValueHolderFactory {
    pub vptr: *const rt::Table,
}

pub static ThreadLocal_a690_ValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_a690_ValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_a690_ValueHolderFactory_vtable {
        destroy: ThreadLocal_a690_ValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_a690_ValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: |p0| rt::pure_virtual(),
    },
},));

impl ThreadLocal_vector_TraceInfo_ValueHolderFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ThreadLocal_vector_TraceInfo_ValueHolderFactory_VTABLE.0.0.slots as *const rt::Table }
    }
}

impl ThreadLocal_Sequence_ptr_ValueHolderFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ThreadLocal_Sequence_ptr_ValueHolderFactory_VTABLE.0.0.slots as *const rt::Table }
    }
}

impl ThreadLocal_a690_ValueHolderFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ThreadLocal_a690_ValueHolderFactory_VTABLE.0.0.slots as *const rt::Table }
    }
}

impl ThreadLocal_vector_TraceInfo_ValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl ThreadLocal_Sequence_ptr_ValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl ThreadLocal_a690_ValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory {
    pub base: ThreadLocal_vector_TraceInfo_ValueHolderFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory),
    pub MakeNewHolder: unsafe fn(
        *const ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory,
    ) -> *mut ThreadLocal_vector_TraceInfo_ValueHolder,
}

pub static ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory_vtable {
        destroy: ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory::MakeNewHolder,
    },
},));

impl ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ThreadLocal_vector_TraceInfo_ValueHolderFactory::dtor(
            this as *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_DefaultValueHolderFactory {
    pub base: ThreadLocal_Sequence_ptr_ValueHolderFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_Sequence_ptr_DefaultValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_Sequence_ptr_DefaultValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_Sequence_ptr_DefaultValueHolderFactory),
    pub MakeNewHolder: unsafe fn(
        *const ThreadLocal_Sequence_ptr_DefaultValueHolderFactory,
    ) -> *mut ThreadLocal_Sequence_ptr_ValueHolder,
}

pub static ThreadLocal_Sequence_ptr_DefaultValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_Sequence_ptr_DefaultValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_Sequence_ptr_DefaultValueHolderFactory_vtable {
        destroy: ThreadLocal_Sequence_ptr_DefaultValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_Sequence_ptr_DefaultValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: ThreadLocal_Sequence_ptr_DefaultValueHolderFactory::MakeNewHolder,
    },
},));

impl ThreadLocal_Sequence_ptr_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ThreadLocal_Sequence_ptr_ValueHolderFactory::dtor(this as *mut ThreadLocal_Sequence_ptr_ValueHolderFactory);
    }
}

impl ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocal_vector_TraceInfo_ValueHolderFactory::new() };
        this.base.vptr =
            &raw const ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ThreadLocal_Sequence_ptr_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocal_Sequence_ptr_ValueHolderFactory::new() };
        this.base.vptr =
            &raw const ThreadLocal_Sequence_ptr_DefaultValueHolderFactory_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ThreadLocal_vector_TraceInfo_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn MakeNewHolder(this: *const Self) -> *mut ThreadLocal_vector_TraceInfo_ValueHolder {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocal_vector_TraceInfo_ValueHolder>())
                as *mut ThreadLocal_vector_TraceInfo_ValueHolder,
            ThreadLocal_vector_TraceInfo_ValueHolder::new(),
        )
    }
}

impl ThreadLocal_Sequence_ptr_DefaultValueHolderFactory {
    #[inline]
    pub unsafe fn MakeNewHolder(this: *const Self) -> *mut ThreadLocal_Sequence_ptr_ValueHolder {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocal_Sequence_ptr_ValueHolder>())
                as *mut ThreadLocal_Sequence_ptr_ValueHolder,
            ThreadLocal_Sequence_ptr_ValueHolder::new(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_InstanceValueHolderFactory {
    pub base: ThreadLocal_a690_ValueHolderFactory,
    pub value_: *mut TestPartResultReporterInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal_a690_InstanceValueHolderFactory_vtable {
    pub destroy: unsafe fn(*mut ThreadLocal_a690_InstanceValueHolderFactory),
    pub delete: unsafe fn(*mut ThreadLocal_a690_InstanceValueHolderFactory),
    pub MakeNewHolder:
        unsafe fn(*const ThreadLocal_a690_InstanceValueHolderFactory) -> *mut ThreadLocal_a690_ValueHolder,
}

pub static ThreadLocal_a690_InstanceValueHolderFactory_VTABLE: rt::Const<(
    rt::VTable<ThreadLocal_a690_InstanceValueHolderFactory_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadLocal_a690_InstanceValueHolderFactory_vtable {
        destroy: ThreadLocal_a690_InstanceValueHolderFactory::dtor,
        delete: |p0| unsafe {
            ThreadLocal_a690_InstanceValueHolderFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeNewHolder: ThreadLocal_a690_InstanceValueHolderFactory::MakeNewHolder,
    },
},));

impl ThreadLocal_a690_InstanceValueHolderFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ThreadLocal_a690_ValueHolderFactory::dtor(this as *mut ThreadLocal_a690_ValueHolderFactory);
    }

    #[inline]
    pub unsafe fn new(value: *mut TestPartResultReporterInterface) -> Self {
        let mut this = Self { base: ThreadLocal_a690_ValueHolderFactory::new(), value_: value };
        this.base.vptr = &raw const ThreadLocal_a690_InstanceValueHolderFactory_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MakeNewHolder(this: *const Self) -> *mut ThreadLocal_a690_ValueHolder {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocal_a690_ValueHolder>()) as *mut ThreadLocal_a690_ValueHolder,
            ThreadLocal_a690_ValueHolder::new((*this).value_),
        )
    }
}

#[inline]
pub unsafe fn IsAlpha(ch: i8) -> bool { isalpha(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsAlNum(ch: i8) -> bool { isalnum(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsDigit(ch: i8) -> bool { isdigit(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsLower(ch: i8) -> bool { islower(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsSpace(ch: i8) -> bool { isspace(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsUpper(ch: i8) -> bool { isupper(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsXDigit(ch: i8) -> bool { isxdigit(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn IsXDigit_u8(ch: u8) -> bool { isxdigit(ch as i32) != 0 }

#[inline]
pub unsafe fn IsXDigit_u16(ch: u16) -> bool {
    let low_byte = ch as u8;
    ch as i32 == low_byte as i32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn IsXDigit_u32(ch: u32) -> bool {
    let low_byte = ch as u8;
    ch == low_byte as u32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn IsXDigit_i32(ch: i32) -> bool {
    let low_byte = ch as u8;
    ch == low_byte as i32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn ToLower(ch: i8) -> i8 { tolower(ch as u8 as i32) as i8 }

#[inline]
pub unsafe fn ToUpper(ch: i8) -> i8 { toupper(ch as u8 as i32) as i8 }

#[inline]
pub unsafe fn StripTrailingSpaces(ret: *mut string, str_: *mut string) {
    let mut it = string::end(str_);
    while !{
        let a_2 = string::begin(str_);
        op_eq___wrap_iter_i8_ptr_ref(it, a_2)
    } && IsSpace(*(*__wrap_iter_i8_ptr::op_dec(&raw mut it)).__Cr_op_deref_const_31ed8())
    {
        it = string::erase(str_, __wrap_iter_const_i8_ptr::new_i8_ptr_0(it));
    }
    string::__Cr_ctor_string_ref_c350e(ret, str_);
}

#[inline]
pub unsafe fn FileNo(file: *mut _IO_FILE) -> i32 { fileno(file) }

#[inline]
pub unsafe fn Stat(path: *const i8, buf: *mut stat) -> i32 { crate::lib::x86_64_linux_gnu::sys::stat::stat(path, buf) }

#[inline]
pub unsafe fn IsDir(st: *const stat) -> bool { ((*st).st_mode & 0o170000) == 0o040000 }

#[inline]
pub unsafe fn DoIsATTY(fd: i32) -> i32 { isatty(fd) }

#[inline]
pub unsafe fn StrCaseCmp(s1: *const i8, s2: *const i8) -> i32 { strcasecmp(s1, s2) }

#[inline]
pub unsafe fn IsATTY(fd: i32) -> i32 {
    // DoIsATTY might change errno (for example ENOTTY in case you redirect stdout
    // to a file on Linux), which is unexpected, so save the previous value, and
    // restore it after the call.
    let savedErrno = *__errno_location();
    let isAttyValue = DoIsATTY(fd);
    *__errno_location() = savedErrno;
    isAttyValue
}

#[inline]
pub unsafe fn FOpen(path: *const i8, mode: *const i8) -> *mut _IO_FILE { fopen(path, mode) }

#[inline]
pub unsafe fn FDOpen(fd: i32, mode: *const i8) -> *mut _IO_FILE { fdopen(fd, mode) }

#[inline]
pub unsafe fn FClose(fp: *mut _IO_FILE) -> i32 { fclose(fp) }

#[inline]
pub unsafe fn Read(fd: i32, buf: *mut rt::c_void, count: u32) -> i32 { read(fd, buf, count as usize) as i32 }

#[inline]
pub unsafe fn Write(fd: i32, buf: *const rt::c_void, count: u32) -> i32 { write(fd, buf, count as usize) as i32 }

#[inline]
pub unsafe fn Close(fd: i32) -> i32 { close(fd) }

#[inline]
pub unsafe fn StrError(errnum: i32) -> *const i8 { strerror(errnum) }

#[inline]
pub unsafe fn GetEnv(name: *const i8) -> *const i8 { getenv(name) }

#[inline]
pub unsafe fn Abort() -> ! { abort() }
