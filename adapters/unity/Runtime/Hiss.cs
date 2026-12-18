using System;
using System.Runtime.InteropServices;

namespace Hiss
{
    public static class Checks
    {
        const string Lib = "hiss_core";
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl, EntryPoint = "hiss_debugger_present")]
        public static extern int Debugger();

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl, EntryPoint = "hiss_verify_build")]
        public static extern int Verify([MarshalAs(UnmanagedType.LPUTF8Str)] string root,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string manifest,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string publicKey);
    }

    public sealed class Drift : SafeHandle
    {
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern IntPtr hiss_drift_new(double ratio);
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern int hiss_drift_tick(Drift clock, double seconds, IntPtr ratio);
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern void hiss_drift_free(IntPtr clock);

        public Drift(double ratio = 0) : base(IntPtr.Zero, true)
        {
            SetHandle(hiss_drift_new(ratio));
            if (IsInvalid) throw new InvalidOperationException("Clock initialization failed");
        }
        public override bool IsInvalid => handle == IntPtr.Zero;
        public int Tick(double seconds) => hiss_drift_tick(this, seconds, IntPtr.Zero);
        protected override bool ReleaseHandle() { hiss_drift_free(handle); return true; }
    }

    public sealed class ProtectedInt : SafeHandle
    {
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern IntPtr hiss_protected_new(long value);
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern int hiss_protected_get(ProtectedInt p, out long value);
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern int hiss_protected_set(ProtectedInt p, long value);
        [DllImport("hiss_core", CallingConvention = CallingConvention.Cdecl)]
        static extern void hiss_protected_free(IntPtr p);

        public ProtectedInt(long value) : base(IntPtr.Zero, true)
        {
            SetHandle(hiss_protected_new(value));
            if (IsInvalid) throw new InvalidOperationException("Value initialization failed");
        }
        public override bool IsInvalid => handle == IntPtr.Zero;
        protected override bool ReleaseHandle() { hiss_protected_free(handle); return true; }
        public long Value
        {
            get
            {
                if (hiss_protected_get(this, out long value) != 0)
                    throw new InvalidOperationException("Protected read failed");
                return value;
            }
            set
            {
                if (hiss_protected_set(this, value) != 0)
                    throw new InvalidOperationException("Protected write failed");
            }
        }
    }

    public sealed class ProtectedFloat : IDisposable
    {
        readonly ProtectedInt bits;
        public ProtectedFloat(float value) => bits = new ProtectedInt(BitConverter.SingleToInt32Bits(value));
        public float Value
        {
            get => BitConverter.Int32BitsToSingle((int)bits.Value);
            set => bits.Value = BitConverter.SingleToInt32Bits(value);
        }
        public void Dispose() => bits.Dispose();
    }
}
