"""Static contracts for native Downloads review; Android device readback is separate."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
ACTIVITY = (ROOT / "BrowserActivity.java").read_text()
REVIEW = (ROOT / "BrowserSavedFileReview.java").read_text()


def section(source, start, end):
    return source.split(start, 1)[1].split(end, 1)[0]


def test_both_owner_download_lists_route_to_the_same_constrained_local_review():
    assert 'control("Open or preview a saved file",()->chooseDownloadReadback(manager,completed,true))' in ACTIVITY
    assert "reviewBrowserSavedFile(download.label(),managedSavedSource(manager,download.id)" in ACTIVITY
    assert "row.name(),signedInSavedSource(row),()->verifySignedInSave(row)" in ACTIVITY
    assert "signedInSavedSource(receipt.uri(),receipt.bytes(),receipt.sha256()),null" in ACTIVITY
    managed = section(ACTIVITY, "private BrowserSavedFileReview.Source managedSavedSource(", "private BrowserSavedFileReview.Source signedInSavedSource(")
    assert "completedDownloadIdentity(manager,id)" in managed and "manager.openDownloadedFile(id)" in managed
    assert "BrowserManagedDownloadJournal.read(" in managed and "prior==null?null:prior.sha256" in managed
    signed = section(ACTIVITY, "private BrowserSavedFileReview.Source signedInSavedSource(Uri", "private void reviewBrowserSavedFile(")
    assert "BrowserDownloadReceipts.identity(getApplicationContext(),uri)" in signed
    assert "file==null||file.pending()||sha256==null" in signed and 'openFileDescriptor(uri,"r")' in signed


def test_preview_is_native_bounded_and_external_read_is_explicitly_rechecked():
    assert "stat.st_size<=IMAGE_BYTES&&BITMAP_TYPES.contains(before.mime())" in REVIEW
    assert "BrowserDownloadContract.previewSampleSize(bounds.outWidth,bounds.outHeight)" in REVIEW
    assert "BitmapFactory.decodeFileDescriptor" in REVIEW
    assert "before.equals(source.identity())" in REVIEW and "same(stat,readStat(reopened,before))" in REVIEW
    assert "WebView" not in REVIEW.split("final class BrowserSavedFileReview", 1)[1]
    open_file = section(ACTIVITY, "private void openReviewedBrowserFile(", "private static android.system.StructStat regularDownloadFile(")
    assert open_file.index("BrowserSavedFileReview.reviewHandoff(source,reviewed,cancelled)") < open_file.index("Intent.createChooser")
    assert "ClipData.newRawUri(" in open_file and "FLAG_GRANT_READ_URI_PERMISSION" in open_file
    assert "FLAG_GRANT_WRITE_URI_PERMISSION" not in open_file and "FLAG_GRANT_PERSISTABLE_URI_PERMISSION" not in open_file


def test_local_baseline_is_saved_only_after_independent_descriptor_reopen():
    verify = section(ACTIVITY, "private void verifyBrowserDownload(", "private void extractVisiblePage(")
    assert verify.index("BrowserDownloadContract.readDestination(") < verify.index("ParcelFileDescriptor reopened=")
    assert verify.index("ParcelFileDescriptor reopened=") < verify.index("BrowserManagedDownloadJournal.compareOrRetain(")
    assert "if(cancelled.get())return;\n                    firstCheck=" in verify
    assert "Saved file matches earlier check" in verify and "No original-source checksum was supplied." in verify
    assert "if(!privateDownload&&!rememberDownload(downloadId,host))" in ACTIVITY
