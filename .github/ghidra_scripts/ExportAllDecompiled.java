// @category REA
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionManager;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.data.StringDataInstance;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

public class ExportAllDecompiled extends GhidraScript {
    @Override
    public void run() throws Exception {
        String outDir = System.getenv("EXPORT_DIR");
        if (outDir == null || outDir.isEmpty()) outDir = ".";
        File dir = new File(outDir);
        dir.mkdirs();

        DecompInterface ifc = new DecompInterface();
        ifc.toggleCCode(true);
        ifc.toggleSyntaxTree(true);
        ifc.openProgram(currentProgram);

        FunctionManager fm = currentProgram.getFunctionManager();
        int total = 0, done = 0, failed = 0;

        try (PrintWriter out = new PrintWriter(new FileWriter(new File(dir, "decompiled.c")))) {
            out.println("// MouseInc.exe v2.13.4 - full decompilation");
            out.println("// program: " + currentProgram.getName());
            out.println("// image base: " + currentProgram.getImageBase());
            for (Function f : fm.getFunctions(true)) {
                if (monitor.isCancelled()) break;
                total++;
                if (f.isThunk()) continue;
                DecompileResults res = ifc.decompileFunction(f, 90, monitor);
                out.println();
                out.println("// ===== " + f.getName() + " @ " + f.getEntryPoint() + " (size=" + f.getBody().getNumAddresses() + ") =====");
                if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                    out.println(res.getDecompiledFunction().getC());
                    done++;
                } else {
                    out.println("// [decompile failed]");
                    failed++;
                }
            }
            out.println();
            out.println("// functions total=" + total + " decompiled=" + done + " failed=" + failed);
        }

        // Export strings (both ASCII and UTF-16)
        try (PrintWriter out = new PrintWriter(new FileWriter(new File(dir, "strings.txt")))) {
            DataIterator it = currentProgram.getListing().getDefinedData(true);
            int n = 0;
            while (it.hasNext() && n < 200000 && !monitor.isCancelled()) {
                Data d = it.next();
                StringDataInstance sdi = StringDataInstance.getStringDataInstance(d);
                if (sdi != null) {
                    String v = sdi.getStringValue();
                    if (v != null && !v.isEmpty()) {
                        out.println(d.getAddress() + "\t" + v.replace("\n", "\\n").replace("\r", ""));
                        n++;
                    }
                }
            }
            out.println("// strings exported: " + n);
        }

        // Export function index
        try (PrintWriter out = new PrintWriter(new FileWriter(new File(dir, "functions.tsv")))) {
            out.println("address\tname\tsize\tparams\tthunk");
            for (Function f : fm.getFunctions(true)) {
                out.println(f.getEntryPoint() + "\t" + f.getName() + "\t" + f.getBody().getNumAddresses()
                    + "\t" + f.getParameterCount() + "\t" + f.isThunk());
            }
        }

        println("EXPORT_OK functions=" + total + " decompiled=" + done + " failed=" + failed);
    }
}