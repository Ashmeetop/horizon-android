package dev.horizon.android;

/** SAF result callback only. The native activity, UI and file operations stay Rust. */
public final class HorizonActivity extends android.app.NativeActivity {
    static { System.loadLibrary("horizon_android"); }
    private native void nativeDocumentResult(int request, int result, String uri);
    private native void nativeGrabStateChanged(boolean grabbing);
    private native void nativeText(String text);

    @SuppressWarnings("unused")
    public final void onGrabStateChanged(boolean grabbing) {
        nativeGrabStateChanged(grabbing);
    }

    @SuppressWarnings("unused")
    public final void onTextChanged(String text) {
        nativeText(text);
    }

    @Override protected void onActivityResult(int request, int result, android.content.Intent data) {
        super.onActivityResult(request, result, data);
        if (request != 4101) return;
        nativeDocumentResult(request, result,
                data == null || data.getData() == null ? null : data.getData().toString());
    }
}
