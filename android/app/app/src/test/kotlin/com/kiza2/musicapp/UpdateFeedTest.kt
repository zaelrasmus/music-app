package com.kiza2.musicapp

import org.json.JSONException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** T21: the pure half of the update check, on GitHub-shaped release lists. */
class UpdateFeedTest {

    @Test
    fun apkNameFollowsTheConvention() {
        assertEquals("music-app-android-0.2.0-2.apk", UpdateFeed.apkName("0.2.0", 2))
    }

    @Test
    fun parsesTheVersionFromAnApkName() {
        assertEquals("0.2.0" to 2, UpdateFeed.parseApkName("music-app-android-0.2.0-2.apk"))
        // A hyphen inside the version name: the code is the last number.
        assertEquals("0.3.0-rc1" to 12, UpdateFeed.parseApkName("music-app-android-0.3.0-rc1-12.apk"))
        assertEquals("1.0.0" to 7, UpdateFeed.parseApkName(UpdateFeed.apkName("1.0.0", 7)))
    }

    @Test
    fun rejectsNamesOutsideTheConvention() {
        listOf(
            "music-app_0.1.0_x64-setup.exe",
            "music-app_0.1.0_amd64.AppImage",
            "music-app-android-0.2.0.apk",
            "music-app-android-0.2.0-2.apk.sig",
            "music-app-android--2.apk",
            "music-app-android-0.2.0-0.apk",
            "music-app-android-0.2.0-99999999999.apk",
            "other-music-app-android-0.2.0-2.apk",
            "music-app-android-0.2.0-2.APK",
        ).forEach { assertNull(it, UpdateFeed.parseApkName(it)) }
    }

    @Test
    fun keepsOnlyPublishedAndroidReleases() {
        val scan = UpdateFeed.scan(RELEASES)
        assertEquals(5, scan.releases)
        assertEquals(listOf("android-0.3.0", "android-0.2.0"), scan.eligible.map { it.tag })
    }

    @Test
    fun theNewestIsTheHighestVersionCode() {
        val newest = UpdateFeed.scan(RELEASES).newest!!
        assertEquals("0.3.0", newest.versionName)
        assertEquals(3, newest.versionCode)
        assertEquals("music-app-android-0.3.0-3.apk", newest.apkName)
        assertEquals(
            "https://github.com/zaelrasmus/music-app/releases/download/android-0.3.0/music-app-android-0.3.0-3.apk",
            newest.downloadUrl,
        )
        assertEquals("Faster search.\r\n- Fixes", newest.notes)
    }

    @Test
    fun offersOnlyANewerVersionCode() {
        val scan = UpdateFeed.scan(RELEASES)
        assertEquals(3, UpdateFeed.offer(scan, currentCode = 1)?.versionCode)
        assertEquals(3, UpdateFeed.offer(scan, currentCode = 2)?.versionCode)
        assertNull(UpdateFeed.offer(scan, currentCode = 3))
        assertNull(UpdateFeed.offer(scan, currentCode = 4))
    }

    @Test
    fun noAndroidReleaseYet() {
        val empty = UpdateFeed.scan("[]")
        assertEquals(0, empty.releases)
        assertNull(empty.newest)
        assertNull(UpdateFeed.offer(empty, currentCode = 1))

        val desktopOnly = UpdateFeed.scan("[$DESKTOP]")
        assertEquals(1, desktopOnly.releases)
        assertNull(desktopOnly.newest)
    }

    @Test
    fun aNullBodyIsEmptyNotes() {
        val release = UpdateFeed.scan("[${android("android-0.2.0", "0.2.0", 2, body = "null")}]").newest!!
        assertEquals("", release.notes)
    }

    @Test
    fun ignoresAnAssetThatIsNotServedOverHttps() {
        val plain = android("android-0.2.0", "0.2.0", 2, url = "http://example.com/music-app-android-0.2.0-2.apk")
        assertNull(UpdateFeed.scan("[$plain]").newest)
    }

    @Test(expected = JSONException::class)
    fun anErrorObjectIsNotAReleaseList() {
        // What GitHub answers when rate limited, with HTTP 403.
        UpdateFeed.scan("""{"message":"API rate limit exceeded","documentation_url":"https://docs.github.com/rest"}""")
    }

    private companion object {
        fun android(
            tag: String,
            name: String,
            code: Int,
            draft: Boolean = false,
            prerelease: Boolean = false,
            body: String = "\"Notes\"",
            url: String = "https://github.com/zaelrasmus/music-app/releases/download/$tag/music-app-android-$name-$code.apk",
        ) = """
            {
              "tag_name": "$tag", "name": "Android $name", "draft": $draft, "prerelease": $prerelease,
              "body": $body,
              "assets": [
                {"name": "music-app-android-$name-$code.apk", "content_type": "application/vnd.android.package-archive",
                 "browser_download_url": "$url"}
              ]
            }
        """

        val DESKTOP = """
            {
              "tag_name": "v0.4.0", "name": "Desktop 0.4.0", "draft": false, "prerelease": false, "body": "Desktop",
              "assets": [
                {"name": "music-app_0.4.0_x64-setup.exe", "browser_download_url": "https://github.com/zaelrasmus/music-app/releases/download/v0.4.0/music-app_0.4.0_x64-setup.exe"},
                {"name": "latest.json", "browser_download_url": "https://github.com/zaelrasmus/music-app/releases/download/v0.4.0/latest.json"}
              ]
            }
        """

        // Newest first, as GitHub lists them.
        val RELEASES = "[" + listOf(
            android("android-0.5.0", "0.5.0", 9, draft = true),
            android("android-0.4.0-beta", "0.4.0-beta", 8, prerelease = true),
            DESKTOP,
            android("android-0.3.0", "0.3.0", 3, body = "\"Faster search.\\r\\n- Fixes\""),
            android("android-0.2.0", "0.2.0", 2),
        ).joinToString(",") + "]"
    }
}
