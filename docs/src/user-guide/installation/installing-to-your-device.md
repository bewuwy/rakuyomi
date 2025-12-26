# Installing to Your Device

After downloading the plugin, follow these instructions to install it on your device.

## Writing Your `settings.json`

The `settings.json` file contains basic settings that rakuyomi needs to work, including:
- **Source lists**: URLs containing information about available sources
- **Languages**: Your preferred reading languages
- **AniList token**: Optional access token to sync your reading progress

Here's a recommended starter configuration that you can customize or use as-is:

Any source that can run on [Aidoku](https://github.com/Aidoku) can also run on [rakuyomi](https://github.com/tachibana-shin/rakuyomi) (except `WebView`)

```json,downloadable:settings.json
{
  "$schema": "https://github.com/tachibana-shin/rakuyomi/releases/download/main/settings.schema.json",
  "source_lists": [
    "https://raw.githubusercontent.com/tachibana-shin/aidoku-community-sources/gh-pages/index.min.json",
    
    "https://aidoku-community.github.io/sources/index.min.json"
  ],
  "languages": ["en"]
}
```

### Optional: Getting an AniList token
You need an AniList OAuth token to sync progress.

```json,downloadable:settings.json
{
  "$schema": "https://github.com/tachibana-shin/rakuyomi/releases/download/main/settings.schema.json",
  "source_lists": [
    "https://raw.githubusercontent.com/tachibana-shin/aidoku-community-sources/gh-pages/index.min.json",
    
    "https://aidoku-community.github.io/sources/index.min.json"
  ],
  "languages": ["en"],
  "anilist_token": "YOUR_ANILIST_TOKEN"
}
```

1. Open https://anilist.co/settings/developer and create a new app. Set the redirect URI to `https://anilist.co/api/v2/oauth/pin`.

Then there are two ways to get the token, explained below. Tokens eventually expire (after 365 days); repeat the steps if sync stops working.

#### Using the helper script

2. Run the script:
   ```sh
   python3 tools/get_anilist_token.py
   ```
3. Enter your client ID and secret when prompted, then follow the instructions to log in and copy your access token.
4. Paste the token into your `anilist_token` setting in `settings.json`.

#### Manual way

2. Build an authorize URL and open it in your browser (replace `CLIENT_ID` with yours):
  `https://anilist.co/api/v2/oauth/authorize?client_id=CLIENT_ID&response_type=code&redirect_uri=https://anilist.co/api/v2/oauth/pin`
3. After you approve, AniList shows a code. Copy it.
4. Exchange the code for a token (replace placeholders):
  ```bash
  curl -X POST https://anilist.co/api/v2/oauth/token \
    -d "grant_type=authorization_code" \
    -d "client_id=CLIENT_ID" \
    -d "client_secret=CLIENT_SECRET" \
    -d "redirect_uri=https://anilist.co/api/v2/oauth/pin" \
    -d "code=PASTE_CODE_HERE"
  ```
5. The JSON response contains `access_token`. Put that value in your `anilist_token` setting.

## Copying the Plugin to Your Device

1. Extract the `.zip` file containing the plugin. You should find a `rakuyomi.koplugin` folder inside.
2. Connect your e-reader to your computer.
3. Navigate to your KOReader installation folder. Common locations include:
   - **Cervantes:** `/mnt/private/koreader`
   - **Kindle:** `koreader/`
   - **Kobo:** `.adds/koreader/`
   - **PocketBook:** `applications/koreader/`

4. Locate the `plugins` folder:
![koreader folder](./images/koreader-folder.png)

5. Copy the entire `rakuyomi.koplugin` folder into the `plugins` folder:
![plugins folder](./images/plugins-folder.png)

6. Return to the KOReader folder and create a new `rakuyomi` folder:
![rakuyomi folder](./images/rakuyomi-folder.png)

7. Copy your `settings.json` file into the new `rakuyomi` folder:
![settings file](./images/settings-file.png)

rakuyomi is now installed on your device! Ready to get started? Check out the [Quickstart Guide](../quickstart.md) to learn how to use it effectively.