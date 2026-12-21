// What libv8.so has in another form than imports.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::member_storage::CageBaseGlobalBase;

unsafe extern "C" {
    pub fn backtrace_symbols(p0: *const Ptr<rt::c_void>, p1: i32) -> *mut Ptr<i8>;
    pub fn backtrace_symbols_fd(p0: *const Ptr<rt::c_void>, p1: i32, p2: i32);
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum12CSPViolationE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum12DebugCommandE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum13EventListenerE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum15InstrumentationE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum16PromiseRejectionE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3DOME() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3OOME() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3XHRE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum4StepE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum5OtherE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum6AssertE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum9AmbiguousE() -> *mut rt::c_void;
    fn address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum9ExceptionE() -> *mut rt::c_void;
    pub fn address_of__ZN2v812BackingStore12EmptyDeleterEPvmS1_() -> *mut rt::c_void;
    fn address_of__ZN2v88Function19kLineOffsetNotFoundE() -> *mut rt::c_void;
    fn address_of__ZN5cppgc12NameProvider11kHiddenNameE() -> *mut rt::c_void;
    fn address_of__ZN5cppgc12NameProvider16kNoNameDeducibleE() -> *mut rt::c_void;
    fn address_of__ZN5cppgc21ProcessHeapStatistics22total_allocated_space_E() -> *mut rt::c_void;
    fn address_of__ZN5cppgc21ProcessHeapStatistics28total_allocated_object_size_E() -> *mut rt::c_void;
    fn address_of__ZN5cppgc8internal12WriteBarrier22write_barrier_enabled_E() -> *mut rt::c_void;
    fn address_of__ZN5cppgc8internal13CagedHeapBase12g_heap_base_E() -> *mut rt::c_void;
    fn address_of__ZN5cppgc8internal13CagedHeapBase17g_age_table_size_E() -> *mut rt::c_void;
    fn address_of__ZN5cppgc8internal14CageBaseGlobal7g_base_E() -> *mut rt::c_void;
}

pub static HIDDEN_NAME: rt::ExternConst<[i8; 13]> =
    rt::ExternConst::new(address_of__ZN5cppgc12NameProvider11kHiddenNameE);

pub static NO_NAME_DEDUCIBLE: rt::ExternConst<[i8; 10]> =
    rt::ExternConst::new(address_of__ZN5cppgc12NameProvider16kNoNameDeducibleE);

pub static AMBIGUOUS_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum9AmbiguousE);

pub static ASSERT_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum6AssertE);

pub static CSP_VIOLATION_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum12CSPViolationE);

pub static DEBUG_COMMAND_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum12DebugCommandE);

pub static DOM_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3DOME);

pub static EVENT_LISTENER_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum13EventListenerE);

pub static EXCEPTION_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum9ExceptionE);

pub static INSTRUMENTATION_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum15InstrumentationE);

pub static OOM_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3OOME);

pub static OTHER_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum5OtherE);

pub static PROMISE_REJECTION_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum16PromiseRejectionE);

pub static XHR_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum3XHRE);

pub static STEP_2: rt::Extern<Ptr<i8>> =
    rt::Extern::new(address_of__ZN12v8_inspector8protocol8Debugger3API6Paused10ReasonEnum4StepE);

pub static LINE_OFFSET_NOT_FOUND: rt::ExternConst<i32> =
    rt::ExternConst::new(address_of__ZN2v88Function19kLineOffsetNotFoundE);

pub static G_HEAP_BASE: rt::Extern<usize> =
    rt::Extern::new(address_of__ZN5cppgc8internal13CagedHeapBase12g_heap_base_E);

pub static G_AGE_TABLE_SIZE: rt::Extern<usize> =
    rt::Extern::new(address_of__ZN5cppgc8internal13CagedHeapBase17g_age_table_size_E);

pub static G_BASE: rt::Extern<CageBaseGlobalBase> =
    rt::Extern::new(address_of__ZN5cppgc8internal14CageBaseGlobal7g_base_E);

pub static TOTAL_ALLOCATED_SPACE: rt::Extern<atomic<usize, __atomic_base<usize>>> =
    rt::Extern::new(address_of__ZN5cppgc21ProcessHeapStatistics22total_allocated_space_E);

pub static TOTAL_ALLOCATED_OBJECT_SIZE: rt::Extern<atomic<usize, __atomic_base<usize>>> =
    rt::Extern::new(address_of__ZN5cppgc21ProcessHeapStatistics28total_allocated_object_size_E);

pub static WRITE_BARRIER_ENABLED: rt::Extern<AtomicEntryFlag> =
    rt::Extern::new(address_of__ZN5cppgc8internal12WriteBarrier22write_barrier_enabled_E);
