#!/usr/bin/env python3

"""
Script to help you get your AniList access token for rakuyomi using the OAuth PIN flow.

This automates the steps:
1. Open the authorize URL in your browser
2. You log in and get a code
3. Script exchanges the code for a token and prints it
"""
import webbrowser
import requests
import sys

AUTH_URL = "https://anilist.co/api/v2/oauth/authorize"
TOKEN_URL = "https://anilist.co/api/v2/oauth/token"
REDIRECT_URI = "https://anilist.co/api/v2/oauth/pin"

def main():
    print("AniList OAuth PIN Helper for rakuyomi\n")
    print("1. Go to https://anilist.co/settings/developer and create a new app if you haven't already.")
    print(f"   Set the redirect URI to: {REDIRECT_URI}\n")
    client_id = input("Enter your AniList client_id: ").strip()
    client_secret = input("Enter your AniList client_secret: ").strip()
    if not client_id.isdigit():
        print("Client ID must be a number.")
        sys.exit(1)
    print("\nOpening browser for authorization...")
    url = f"{AUTH_URL}?client_id={client_id}&response_type=code&redirect_uri={REDIRECT_URI}"
    print(f"If your browser does not open, go to this URL manually:\n{url}\n")
    webbrowser.open(url)
    code = input("After authorizing, paste the code AniList gives you here: ").strip()
    print("\nExchanging code for access token...")
    resp = requests.post(TOKEN_URL, data={
        "grant_type": "authorization_code",
        "client_id": client_id,
        "client_secret": client_secret,
        "redirect_uri": REDIRECT_URI,
        "code": code,
    })
    if resp.status_code != 200:
        print("Error:", resp.text)
        sys.exit(1)
    token = resp.json()["access_token"]
    print("\nYour AniList access token (copy this into your settings.json):\n")
    print(token)

if __name__ == "__main__":
    main()
