// Copyright (c) 2026 WanLan_AP. MIT. See LICENSE.
import SwiftUI
import UIKit
import WebKit
import AVFoundation

@main
struct RhythmMarketApp: App {
    var body: some Scene {
        WindowGroup {
            LocalGame()
                .ignoresSafeArea()
                .statusBarHidden(true)
                .persistentSystemOverlays(.hidden)
                .preferredColorScheme(.dark)
        }
    }
}

private struct LocalGame: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> GameController { GameController() }
    func updateUIViewController(_ controller: GameController, context: Context) {}
}

private final class GameController: UIViewController, WKNavigationDelegate {
    private var player: WKWebView!
    private let song = Bundle.main.url(forResource: "Game", withExtension: "html")

    override func loadView() {
        let settings = WKWebViewConfiguration()
        settings.websiteDataStore = .nonPersistent()
        settings.allowsInlineMediaPlayback = true
        settings.mediaTypesRequiringUserActionForPlayback = .all
        settings.defaultWebpagePreferences.allowsContentJavaScript = true
        settings.preferences.javaScriptCanOpenWindowsAutomatically = false
        player = WKWebView(frame: .zero, configuration: settings)
        player.isOpaque = false
        player.backgroundColor = .black
        player.scrollView.backgroundColor = .black
        player.scrollView.contentInsetAdjustmentBehavior = .never
        player.scrollView.bounces = false
        player.allowsLinkPreview = false
        player.navigationDelegate = self
        view = player
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        // Playback begins on a tap. Do not start a recording or request the microphone.
        try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .default)
        NotificationCenter.default.addObserver(
            self, selector: #selector(willPause(_:)),
            name: UIApplication.willResignActiveNotification, object: nil
        )
        openGame()
    }

    private func openGame() {
        guard let file = song else {
            let label = UILabel()
            label.text = "缺少 Game.html，请重新导出游戏工程。"
            label.textColor = .white
            label.textAlignment = .center
            label.numberOfLines = 0
            label.frame = view.bounds
            label.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            view.addSubview(label)
            return
        }
        // WebKit reads only the one embedded game. No server or external music.
        player.loadFileURL(file, allowingReadAccessTo: file)
    }

    @objc private func willPause(_ notification: Notification) {
        player.evaluateJavaScript("window.dispatchEvent(new Event('blur'))", completionHandler: nil)
    }

    func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let url = navigationAction.request.url, url.isFileURL,
              let file = song, url.standardizedFileURL.path == file.standardizedFileURL.path,
              navigationAction.targetFrame?.isMainFrame == true else {
            decisionHandler(.cancel)
            return
        }
        decisionHandler(.allow)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        openGame()
    }
}
