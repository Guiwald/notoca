// Retours — le calque des versions web : ouvre la page d'avis par-dessus le jeu, sans le quitter.
// Partie du module Retours (dossier `retours/`, copié tel quel). Un jeu le sert avec lui (copié dans sa version web,
// pour qu'il marche hors ligne) ; une simple page web peut aussi le charger depuis https://retours.guiwald.me/calque.js.
//
//   Retours.ouvrir({ app: 'notoca', nom: 'Notoca', version: '1.3.0', contexte: 'niveau 12', canvas: '#glcanvas' })
//   Retours.ouvert()        → true tant que le calque est ouvert (le jeu se met en pause)
//   Retours.lien({...})     → l'adresse de la page, pour l'ouvrir ailleurs (Android, ordinateur)
//
// Jeux macroquad / miniquad : le script se déclare aussi comme greffon miniquad, avec deux fonctions pour le Rust :
//   retours_ouvrir(ptr, len)  : ouvre le calque ; la chaîne est un JSON {app, nom, version, contexte, langue, couleur}
//   retours_ouvert() -> u32   : 1 tant que le calque est ouvert, et encore une image après sa fermeture
// (miniquad_add_plugin doit exister : charger ce script après mq_js_bundle.js et avant load("….wasm")).
(function () {
  'use strict';
  // Essais en local : la page du jeu peut poser window.RETOURS_ADRESSE et window.RETOURS_RELAIS avant ce script
  // (ex. le faux relais, http://127.0.0.1:8790/). Ne jamais les laisser dans une version publiée.
  var ADRESSE = window.RETOURS_ADRESSE || 'https://retours.guiwald.me/';
  var VERSION = '1.3.0';
  var calque = null;
  // Après la fermeture, le calque compte encore comme ouvert le temps d'une image : le clic ou la touche qui l'a
  // fermé ne revient pas dans le jeu (un Échap pris pour « Retour », un relâchement de clic sur la grille).
  var grace = false, tour = 0;
  function ouvertOuPresque() { return !!calque || grace; }
  // La pause se lève deux images après la fermeture. Dans un onglet caché, le navigateur ne donne plus d'image : elle
  // se lève tout de suite (le jeu ne tourne pas, aucun geste ne peut lui revenir).
  function leverLaGrace() {
    var mien = ++tour;
    grace = true;
    function lever() { if (mien === tour) { grace = false; document.removeEventListener('visibilitychange', siCache); } }
    function siCache() { if (document.hidden) lever(); }
    if (document.hidden) { setTimeout(lever, 0); return; }
    document.addEventListener('visibilitychange', siCache);
    requestAnimationFrame(function () { requestAnimationFrame(lever); });
  }

  function lien(o) {
    o = o || {};
    var base = o.adresse || ADRESSE;
    var q = new URLSearchParams();
    var mettre = function (k, v) { if (v !== undefined && v !== null && String(v) !== '') q.set(k, String(v)); };
    mettre('app', o.app); mettre('nom', o.nom); mettre('v', o.version); mettre('commit', o.commit); mettre('p', o.plateforme || 'web');
    mettre('ctx', o.contexte); mettre('lang', o.langue); mettre('c', o.couleur);
    if (o.calque) q.set('calque', '1');
    var relais = o.relais || window.RETOURS_RELAIS;
    if (relais) q.set('relais', relais);       // essais en local seulement (la page l'ignore ailleurs)
    return base + (base.indexOf('?') < 0 ? '?' : '&') + q.toString();
  }

  // L'image du jeu. Un canvas WebGL sans preserveDrawingBuffer (miniquad) est vidé après chaque affichage : on la prend
  // donc juste après le dessin d'une image, en enveloppant le prochain requestAnimationFrame demandé par le jeu.
  function capturer(canvas) {
    return new Promise(function (res) {
      if (!canvas || !canvas.toDataURL) return res(null);
      var raf = window.requestAnimationFrame, fini = false;
      function prendre() {
        if (fini) return; fini = true;
        var d = null;
        try { d = canvas.toDataURL('image/jpeg', 0.85); } catch (e) { d = null; }
        res(d && !vide(canvas) ? d : null);
      }
      window.requestAnimationFrame = function (cb) {
        window.requestAnimationFrame = raf;
        return raf.call(window, function (t) { cb(t); prendre(); });
      };
      // Un jeu qui ne dessine pas d'autre image dans les 400 ms : on prend ce qu'il y a. Sauf dans un onglet caché, où
      // le jeu ne tourne pas et son tampon est vide : l'image viendra au retour de l'onglet, à la première image.
      function auBout() {
        if (fini) return;
        if (document.hidden) {
          document.addEventListener('visibilitychange', function revenu() {
            if (document.hidden) return;
            document.removeEventListener('visibilitychange', revenu);
            setTimeout(auBout, 400);
          });
          return;
        }
        if (window.requestAnimationFrame !== raf) window.requestAnimationFrame = raf;
        prendre();
      }
      setTimeout(auBout, 400);
    });
  }
  // Un tampon déjà vidé (WebGL sans preserveDrawingBuffer, lu hors d'une image) est entièrement transparent quand le
  // contexte a un canal alpha, ce qui est le cas de miniquad (mesuré avec macroquad 0.4.16) : il ne vaut pas la peine
  // d'être joint. Un écran de jeu, même d'une seule couleur, est opaque : il l'est. (Jusqu'à la
  // 1.1.0, une image d'une seule couleur à 16 × 16 était jetée : un fond uni avec du texte fin passait pour vide.)
  function vide(canvas) {
    try {
      var c = document.createElement('canvas'); c.width = 16; c.height = 16;
      var g = c.getContext('2d'); g.drawImage(canvas, 0, 0, 16, 16);
      var p = g.getImageData(0, 0, 16, 16).data;
      for (var i = 3; i < p.length; i += 4) { if (p[i] !== 0) return false; }
      return true;
    } catch (e) { return false; }
  }

  function ouvrir(o) {
    o = o || {};
    if (calque) return;
    var canvas = typeof o.canvas === 'string' ? document.querySelector(o.canvas) : (o.canvas || document.querySelector('canvas'));
    var image = o.image === false ? Promise.resolve(null) : capturer(canvas);
    var adresse = lien(Object.assign({}, o, { calque: true, plateforme: o.plateforme || 'web' }));
    var origine = new URL(adresse, location.href).origin;
    var fond = document.createElement('div');
    fond.setAttribute('data-retours', VERSION);
    // Téléphone : un panneau qui monte du bas, le haut du jeu reste visible (comme l'onglet partiel d'Android).
    // Écran large : une fenêtre au centre.
    var etroit = window.innerWidth < 640;
    fond.style.cssText = 'position:fixed;inset:0;z-index:2147483000;background:rgba(10,12,16,.45);display:flex;justify-content:center;' +
      (etroit ? 'align-items:flex-end;padding:0;' : 'align-items:center;padding:8px;');
    var cadre = document.createElement('iframe');
    cadre.src = adresse;
    cadre.title = o.titre || 'Donner mon avis';
    cadre.setAttribute('allow', 'microphone');
    cadre.style.cssText = 'border:0;background:transparent;color-scheme:normal;' +
      (etroit ? 'width:100%;height:min(78%,760px);border-radius:18px 18px 0 0;' : 'width:min(580px,100%);height:min(760px,100%);border-radius:18px;');
    fond.appendChild(cadre);
    var avantFocus = document.activeElement;
    var pret = false, donnee;
    // (Le cadre peut être fermé avant que l'image arrive : elle n'est alors envoyée nulle part.)
    function envoyerImage() { if (pret && donnee && cadre.contentWindow) cadre.contentWindow.postMessage({ retours: 'image', data: donnee }, origine); }
    image.then(function (d) { donnee = d; envoyerImage(); });
    function surMessage(ev) {
      if (ev.source !== cadre.contentWindow || ev.origin !== origine || !ev.data) return;
      if (ev.data.retours === 'pret') { pret = true; envoyerImage(); }
      else if (ev.data.retours === 'envoye') { if (o.surEnvoi) try { o.surEnvoi(); } catch (e) { /* rien */ } }
      else if (ev.data.retours === 'fermer') fermer();
    }
    function surTouche(ev) {
      if (ev.key !== 'Escape') return;
      // L'Échap ferme le calque, et lui seul : le jeu ne le reçoit pas.
      ev.preventDefault(); ev.stopImmediatePropagation();
      fermer();
    }
    function fermer() {
      if (!calque) return;
      window.removeEventListener('message', surMessage);
      window.removeEventListener('keydown', surTouche, true);
      fond.remove(); calque = null;
      leverLaGrace();
      if (avantFocus && avantFocus.focus) try { avantFocus.focus(); } catch (e) { /* rien */ }
      if (o.surFermeture) try { o.surFermeture(); } catch (e) { /* rien */ }
    }
    fond.addEventListener('click', function (ev) { if (ev.target === fond) fermer(); });
    window.addEventListener('message', surMessage);
    window.addEventListener('keydown', surTouche, true);
    document.body.appendChild(fond);
    calque = { fermer: fermer };
    setTimeout(function () { try { cadre.focus(); } catch (e) { /* rien */ } }, 50);
  }

  window.Retours = { ouvrir: ouvrir, ouvert: ouvertOuPresque, fermer: function () { if (calque) calque.fermer(); }, lien: lien, version: VERSION };

  // Greffon miniquad (macroquad) : le Rust appelle retours_ouvrir(json) et lit retours_ouvert() à chaque image.
  if (typeof window.miniquad_add_plugin === 'function') {
    window.miniquad_add_plugin({
      name: 'retours', version: VERSION,
      register_plugin: function (importObject) {
        importObject.env.retours_ouvrir = function (ptr, len) {
          var o = {};
          try { o = JSON.parse(new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len))); } catch (e) { o = {}; }
          o.canvas = o.canvas || '#glcanvas';
          setTimeout(function () { ouvrir(o); }, 0);   // hors de l'image en cours du jeu
        };
        importObject.env.retours_ouvert = function () { return ouvertOuPresque() ? 1 : 0; };
      }
    });
  }
})();
