// ================= HEADER DISCLOSURE =================
// File: SovereignHook.cs
// Purpose: NinjaTrader strategy hook for Sovereign HUD
// Functions: Read MMF snapshot, gate execution
// =====================================================

using System;
using System.IO.MemoryMappedFiles;
using NinjaTrader.NinjaScript;

namespace NinjaTrader.NinjaScript.Strategies
{
    public class SovereignHook : Strategy
    {
        protected override void OnBarUpdate()
        {
            try
            {
                using (var mmf = MemoryMappedFile.OpenExisting("SOVEREIGN_HUD_STATE"))
                using (var accessor = mmf.CreateViewAccessor())
                {
                    byte[] buffer = new byte[1024];
                    accessor.ReadArray(0, buffer, 0, buffer.Length);
                    string snapshot = System.Text.Encoding.UTF8.GetString(buffer).Trim('\0');

                    if (snapshot.Contains("VERDICT=CLEARED"))
                    {
                        // Sovereign HUD cleared system — allow trade
                        EnterLong();
                    }
                    else
                    {
                        // Sovereign HUD blocked system — do not trade
                        Print("HUD verdict blocked trade: " + snapshot);
                    }
                }
            }
            catch (Exception ex)
            {
                Print("HUD MMF read error: " + ex.Message);
            }
        }
    }
}

// ================= FOOTER CLOSURE ====================
// End of SovereignHook.cs
// Forensic integrity marker: NT GATE COMPLETE
// =====================================================
